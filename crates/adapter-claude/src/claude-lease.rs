use std::io;
use std::path::Path;

use markhor_run_cgroup::{RunCgroup, own_base};
use tokio::process::{Child, Command};

/* Linux joins its run's cgroup before exec; else plain */
pub fn spawn_leased(
    build: impl Fn() -> Command,
    run_id: &str,
) -> io::Result<(Child, Option<RunCgroup>)> {
    spawn_leased_in(own_base().as_deref(), build, run_id)
}

fn spawn_leased_in(
    base: Option<&Path>,
    build: impl Fn() -> Command,
    run_id: &str,
) -> io::Result<(Child, Option<RunCgroup>)> {
    let lease = base.and_then(|base| RunCgroup::create_in(base, run_id));
    let joiner = lease.as_ref().and_then(|lease| lease.joiner().ok());
    let Some(join) = joiner else {
        return Ok((build().spawn()?, None));
    };
    let mut command = build();

    /* SAFETY: the joiner only calls open, write and close */
    unsafe {
        command.pre_exec(join);
    }

    match command.spawn() {
        Ok(child) => Ok((child, lease)),
        Err(error) => {
            tracing::warn!(%error, "run cgroup join failed; starting without it");

            if let Some(lease) = &lease
                && let Err(error) = lease.remove()
            {
                tracing::debug!(%error, "unused run cgroup kept");
            }

            Ok((build().spawn()?, None))
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn quick() -> Command {
        let mut command = Command::new("/bin/sh");

        command.args(["-c", "exit 0"]);

        command
    }

    #[tokio::test]
    async fn the_child_joins_its_lease_before_it_runs() {
        let base = tempfile::tempdir().unwrap();
        let procs = base.path().join("markhor-run-local-r1/cgroup.procs");

        std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

        let lease = RunCgroup::create_in(base.path(), "r1").unwrap();

        std::fs::write(&procs, "").unwrap();

        let (mut child, kept) = spawn_leased_in(Some(base.path()), quick, "r1").unwrap();

        child.wait().await.unwrap();
        assert_eq!(kept, Some(lease));
        assert_eq!(std::fs::read_to_string(procs).unwrap(), "0");
    }

    #[tokio::test]
    async fn a_failed_join_still_starts_the_agent_without_a_lease() {
        let base = tempfile::tempdir().unwrap();

        std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

        /* the lease has no procs file to join through */
        let (mut child, kept) = spawn_leased_in(Some(base.path()), quick, "r2").unwrap();

        child.wait().await.unwrap();
        assert_eq!(kept, None);
    }

    #[tokio::test]
    async fn without_a_base_the_agent_starts_plain() {
        let (mut child, kept) = spawn_leased_in(None, quick, "r3").unwrap();

        child.wait().await.unwrap();
        assert_eq!(kept, None);
    }
}
