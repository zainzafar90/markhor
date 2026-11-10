use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::process::Command;
use tokio::sync::{Notify, watch};

use crate::dispatch::active_runs::ActiveRuns;
use crate::update::asset::parse_checksum;
use crate::update::attempt::{INSTALL_LOG, PACKAGE_DIR, pending, record, remove_leftovers};
use crate::update::download::{download_verified, fetch_checksum_file};
use crate::update::install_failure::Failure;
use crate::update::install_outcome::settle_failed_launch;
use crate::update::launch::{restart_under_way, run_installer};
use crate::update::rollback_keep::{discard_staged, promote_kept, stage_this_version};
use crate::update::rollback_space::{copies_fit, preflight};
use crate::update::service::Updates;
use crate::update::state::Install;
use crate::update::version::{is_newer, parse_release};

const UNPACK_TIMEOUT: Duration = Duration::from_secs(120);
/* SIGTERM reaches us with the installer's */
const RESTART_GRACE: Duration = Duration::from_secs(15);

async fn unpack(archive: &Path, into: &Path) -> Result<(), Failure> {
    tokio::fs::create_dir_all(into)
        .await
        .map_err(|_| Failure::Disk)?;

    let mut tar = Command::new("tar");

    tar.arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(into)
        .kill_on_drop(true);

    match tokio::time::timeout(UNPACK_TIMEOUT, tar.status()).await {
        Ok(Ok(status)) if status.success() => Ok(()),
        _ => Err(Failure::Unpack),
    }
}

/* the package names its own version */
fn package_version(package: &Path, current: &str) -> Result<String, Failure> {
    let text =
        std::fs::read_to_string(package.join("markhor/VERSION")).map_err(|_| Failure::Unpack)?;
    let version = text.trim();

    if parse_release(version).is_none() || !package.join("markhor/install.sh").is_file() {
        return Err(Failure::Unpack);
    }

    match is_newer(current, version) {
        Some(true) => Ok(version.to_owned()),
        _ => Err(Failure::NotNewer),
    }
}

async fn fetch_package(updates: &Updates, asset: &str, current: &str) -> Result<(), Failure> {
    let source = &updates.source;
    let sums = fetch_checksum_file(&source.download_url(&format!("{asset}.sha256")), current)
        .await
        .map_err(Failure::Download)?;
    let digest = parse_checksum(&sums, asset).ok_or(Failure::ChecksumFile)?;
    let archive = updates.dir.join(asset);

    download_verified(&source.download_url(asset), current, &archive, &digest)
        .await
        .map_err(Failure::Download)?;

    unpack(&archive, &updates.dir.join(PACKAGE_DIR)).await
}

async fn install(
    updates: &Updates,
    active_runs: &ActiveRuns,
    shutdown: watch::Receiver<bool>,
    asset: &str,
) -> Result<(), Failure> {
    let current = updates.current.as_deref().ok_or(Failure::NotNewer)?;
    let dir = &updates.dir;

    remove_leftovers(dir);

    if pending(dir) {
        return Err(Failure::Unsettled);
    }

    std::fs::create_dir_all(dir).map_err(|_| Failure::Disk)?;
    preflight(dir).map_err(Failure::LowDisk)?;
    fetch_package(updates, asset, current).await?;

    let package = dir.join(PACKAGE_DIR);
    let version = package_version(&package, current)?;

    copies_fit(dir, &package).map_err(Failure::LowDisk)?;
    stage_this_version(dir, current)
        .await
        .map_err(Failure::Keep)?;

    let gate = match active_runs.gate_when_idle() {
        Ok(gate) => gate,
        Err(running) => {
            if let Err(error) = discard_staged(dir) {
                tracing::warn!(%error, "cannot remove the unused rollback copy");
            }

            return Err(Failure::RunsActive(running));
        }
    };

    promote_kept(dir).map_err(Failure::Keep)?;

    let installed = launch(updates, shutdown, &package, version, current).await;

    match installed {
        /* no run starts before this process exits */
        Ok(()) => std::mem::forget(gate),
        Err(_) => settle_failed_launch(dir),
    }

    installed
}

async fn launch(
    updates: &Updates,
    shutdown: watch::Receiver<bool>,
    package: &Path,
    version: String,
    current: &str,
) -> Result<(), Failure> {
    let dir = &updates.dir;

    record(dir, &version).map_err(|_| Failure::Disk)?;
    updates.set_install(Install::Restarting {
        target: version.clone(),
    });
    tracing::info!(
        current,
        target = version,
        "update downloaded and verified; installing"
    );

    let exit = run_installer(&package.join("markhor/install.sh"), &dir.join(INSTALL_LOG)).await;

    let killed = exit.as_ref().is_ok_and(|status| status.code().is_none());

    /* killed by the restart: the next start settles */
    if killed && restart_under_way(shutdown, RESTART_GRACE).await {
        return Ok(());
    }

    match exit {
        Ok(status) if status.success() => Err(Failure::NoRestart),
        Ok(status) => Err(Failure::Installer(status.code())),
        Err(error) => {
            tracing::error!(%error, "cannot start the installer");

            Err(Failure::Launch)
        }
    }
}

/* success ends this process; only failures land here */
pub async fn run_install(
    updates: Arc<Updates>,
    active_runs: Arc<ActiveRuns>,
    scheduler: Arc<Notify>,
    shutdown: watch::Receiver<bool>,
    asset: &'static str,
    target: String,
) {
    let Err(failure) = install(&updates, &active_runs, shutdown, asset).await else {
        return;
    };

    /* queued chats skipped while the gate held */
    scheduler.notify_one();

    tracing::warn!(?failure, target, "update not installed");
    remove_leftovers(&updates.dir);
    updates.set_install(Install::Failed {
        message: failure.message(&updates.dir.join(INSTALL_LOG)),
    });
}
