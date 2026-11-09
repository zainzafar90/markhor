use std::path::{Path, PathBuf};

use markhor_run_cgroup::{own_base, sweep_leases};

/* Linux only; elsewhere the identity walk is all there is */
pub async fn sweep_run_leases() -> usize {
    sweep_in(own_base()).await + sweep_cursor_scopes().await
}

async fn sweep_cursor_scopes() -> usize {
    match markhor_adapter_cursor::sweep_scopes().await {
        Ok(killed) => killed,
        Err(error) => {
            tracing::error!(%error, "cursor scope sweep failed");

            0
        }
    }
}

async fn sweep_in(base: Option<PathBuf>) -> usize {
    let Some(base) = base else {
        return 0;
    };

    match tokio::task::spawn_blocking(move || sweep(&base)).await {
        Ok(killed) => killed,
        Err(error) => {
            tracing::error!(%error, "run cgroup sweep stopped");

            0
        }
    }
}

fn sweep(base: &Path) -> usize {
    match sweep_leases(base) {
        Ok(killed) => killed,
        Err(error) => {
            tracing::error!(base = %base.display(), %error, "run cgroup sweep failed");

            0
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[tokio::test]
    async fn a_dead_servers_populated_lease_is_killed_at_boot() {
        let base = tempfile::tempdir().unwrap();
        let lease = base.path().join(format!(
            "markhor-run-{}-r1",
            markhor_run_cgroup::namespace()
        ));

        std::fs::create_dir(&lease).unwrap();
        std::fs::write(lease.join("cgroup.events"), "populated 1\n").unwrap();

        assert_eq!(sweep_in(Some(base.path().to_owned())).await, 1);
        assert_eq!(
            std::fs::read_to_string(lease.join("cgroup.kill")).unwrap(),
            "1"
        );
    }

    #[tokio::test]
    async fn no_cgroup_base_means_nothing_to_sweep() {
        assert_eq!(sweep_in(None).await, 0);
    }

    #[tokio::test]
    async fn an_unreadable_base_is_logged_and_counts_nothing() {
        let base = tempfile::tempdir().unwrap();

        assert_eq!(sweep_in(Some(base.path().join("missing"))).await, 0);
    }
}
