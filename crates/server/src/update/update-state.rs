use serde::Serialize;

/* what this server knows about published releases */
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Release {
    /* no release tag: never offers an update */
    SourceBuild,
    Unchecked,
    UpToDate {
        latest: String,
        checked_at_unix: u64,
    },
    Available {
        latest: String,
        notes_url: String,
        checked_at_unix: u64,
    },
    CheckFailed {
        checked_at_unix: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Install {
    Idle,
    Downloading { target: String },
    /* installer launched; this process ends with the restart */
    Restarting { target: String },
    Failed { message: String },
    /* the restart came back on the target */
    Updated { version: String },
}

impl Install {
    pub fn in_progress(&self) -> bool {
        matches!(self, Self::Downloading { .. } | Self::Restarting { .. })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    /* None for source builds */
    pub current: Option<String>,
    pub release: Release,
    pub install: Install,
    /* owner device, and an update is offered */
    pub can_install: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    SourceBuild,
    NothingNewer,
    NoPackage,
    Unsigned,
    Busy,
    RunsActive(usize),
}

impl Refusal {
    pub fn message(self) -> String {
        match self {
            Self::SourceBuild => "This Markhor was built from source; update it from source".into(),
            Self::NothingNewer => "There is no newer Markhor release to install".into(),
            Self::NoPackage => "There is no Markhor package for this OS and CPU".into(),
            Self::Unsigned => {
                "This build has no update signing key. Install the new version with the install command".into()
            }
            Self::Busy => "An update is already in progress".into(),
            Self::RunsActive(1) => {
                "A chat is still running. Let it finish or stop it, then update".into()
            }
            Self::RunsActive(count) => {
                format!(
                    "{count} chats are still running. Let them finish or stop them, then update"
                )
            }
        }
    }
}

/* the restart ends every running turn */
pub fn install_refusal(
    release: &Release,
    install: &Install,
    asset: Option<&str>,
    active_runs: usize,
) -> Option<Refusal> {
    if matches!(release, Release::SourceBuild) {
        return Some(Refusal::SourceBuild);
    }

    if install.in_progress() {
        return Some(Refusal::Busy);
    }

    if !matches!(release, Release::Available { .. }) {
        return Some(Refusal::NothingNewer);
    }

    if asset.is_none() {
        return Some(Refusal::NoPackage);
    }

    if active_runs > 0 {
        return Some(Refusal::RunsActive(active_runs));
    }

    None
}

#[cfg(test)]
#[path = "update-state-tests.rs"]
mod tests;
