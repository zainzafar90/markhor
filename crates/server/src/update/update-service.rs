use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::{Notify, watch};

use crate::dispatch::active_runs::ActiveRuns;
use crate::sync::poison_lock::lock;
use crate::update::asset::this_asset;
use crate::update::attempt::settle;
use crate::update::check::fetch_latest;
use crate::update::install::run_install;
use crate::update::source::ReleaseSource;
use crate::update::state::{Install, Refusal, Release, UpdateStatus, install_refusal};
use crate::update::version::{built_release, is_newer};

pub const UPDATE_DIR: &str = "update";
/* on-demand checks inside this reuse the last answer */
const RECHECK_FLOOR_SECS: u64 = 60;

struct State {
    release: Release,
    install: Install,
    /* wall clock: counts while a Mac sleeps */
    last_check_unix: Option<u64>,
}

pub struct Updates {
    pub(crate) current: Option<String>,
    pub(crate) source: ReleaseSource,
    /* <data dir>/update: package, attempt record, installer log */
    pub(crate) dir: PathBuf,
    state: Mutex<State>,
    checking: tokio::sync::Mutex<()>,
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

impl Updates {
    pub fn open(data_dir: &Path) -> Result<Arc<Self>, String> {
        let source = ReleaseSource::from_process()?;
        let current = built_release().map(str::to_owned);

        if current.is_some() && source.key().is_none() {
            tracing::warn!("self-update is off: this build has no update signing key");
        }

        Ok(Arc::new(Self::new(
            current,
            source,
            data_dir.join(UPDATE_DIR),
        )))
    }

    pub fn new(current: Option<String>, source: ReleaseSource, dir: PathBuf) -> Self {
        let install = settle(&dir, current.as_deref());
        let release = match current {
            Some(_) => Release::Unchecked,
            None => Release::SourceBuild,
        };

        Self {
            current,
            source,
            dir,
            state: Mutex::new(State {
                release,
                install,
                last_check_unix: None,
            }),
            checking: tokio::sync::Mutex::new(()),
        }
    }

    pub fn status(&self, is_owner: bool) -> UpdateStatus {
        let state = lock(&self.state);
        let offered = install_refusal(&state.release, &state.install, this_asset(), 0).is_none()
            && self.source.key().is_some();

        UpdateStatus {
            current: self.current.clone(),
            release: state.release.clone(),
            install: state.install.clone(),
            can_install: is_owner && offered,
        }
    }

    pub(crate) fn set_install(&self, install: Install) {
        lock(&self.state).install = install;
    }

    fn release_after(&self, current: &str, latest: Result<String, &'static str>) -> Release {
        let checked_at_unix = now_unix();

        match latest {
            Ok(latest) if is_newer(current, &latest) == Some(true) => Release::Available {
                notes_url: self.source.notes_url(&latest),
                latest,
                checked_at_unix,
            },
            Ok(latest) => Release::UpToDate {
                latest,
                checked_at_unix,
            },
            Err(_) => match &lock(&self.state).release {
                /* a failed check keeps what we knew */
                known @ (Release::Available { .. } | Release::UpToDate { .. }) => known.clone(),
                _ => Release::CheckFailed { checked_at_unix },
            },
        }
    }

    pub async fn check(&self, on_demand: bool) {
        let Some(current) = self.current.as_deref() else {
            return;
        };
        let _one_at_a_time = self.checking.lock().await;
        let fresh = self
            .last_check_unix()
            .is_some_and(|at| now_unix().saturating_sub(at) < RECHECK_FLOOR_SECS);

        if on_demand && fresh {
            return;
        }

        let latest = fetch_latest(&self.source, current).await.map_err(|error| {
            tracing::warn!(class = error.class(), "update check failed");

            error.class()
        });

        if let Ok(tag) = &latest {
            tracing::info!(current, latest = %tag, "update check done");
        }

        let release = self.release_after(current, latest);
        let mut state = lock(&self.state);

        state.release = release;
        state.last_check_unix = Some(now_unix());
    }

    pub fn last_check_unix(&self) -> Option<u64> {
        lock(&self.state).last_check_unix
    }

    pub fn start_install(
        self: &Arc<Self>,
        active_runs: Arc<ActiveRuns>,
        scheduler: Arc<Notify>,
        shutdown: watch::Receiver<bool>,
    ) -> Result<(), Refusal> {
        let asset = this_asset();
        let mut state = lock(&self.state);

        if let Some(refusal) =
            install_refusal(&state.release, &state.install, asset, active_runs.count())
        {
            return Err(refusal);
        }

        if self.source.key().is_none() {
            return Err(Refusal::Unsigned);
        }

        let (Release::Available { latest, .. }, Some(asset)) = (&state.release, asset) else {
            return Err(Refusal::NothingNewer);
        };
        let target = latest.clone();

        state.install = Install::Downloading {
            target: target.clone(),
        };
        tokio::spawn(run_install(
            self.clone(),
            active_runs,
            scheduler,
            shutdown,
            asset,
            target,
        ));

        Ok(())
    }
}
