use std::ffi::OsString;
use std::process::{ExitStatus, Output, Stdio};
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

use crate::group::Cleanup;

/* a stalled manager must not stall the stop */
pub const BOUND: Duration = Duration::from_secs(5);

/* systemctl kill exits 5 for a unit that is not loaded */
const NOT_LOADED: i32 = 5;

pub async fn run(argv: &[OsString], bound: Duration) -> Result<Output, String> {
    let Some((program, args)) = argv.split_first() else {
        return Err("no command to run".to_owned());
    };
    let name = program.to_string_lossy();
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();

    match timeout(bound, output).await {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(error)) => Err(format!("cannot run {name}: {error}")),
        Err(_) => Err(format!("{name} did not finish within {bound:?}")),
    }
}

/* only success or an unloaded unit leaves nothing running */
pub fn judged(status: &ExitStatus) -> Result<(), String> {
    match status.code() {
        Some(0 | NOT_LOADED) => Ok(()),
        _ => Err(format!("systemctl kill failed: {status}")),
    }
}

/* a scope we could not stop may still hold tools */
pub fn scoped_cleanup(cleanup: Cleanup, scope: Result<(), String>) -> Cleanup {
    match (cleanup, scope) {
        (Cleanup::Reaped, Err(error)) => {
            tracing::error!(%error, "cursor scope may still be running");

            Cleanup::Unknown(error)
        }
        (cleanup, _) => cleanup,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::ExitStatusExt;

    #[test]
    fn a_scope_that_would_not_stop_fails_a_clean_reap() {
        let failed = Err("systemctl timed out".to_owned());

        assert_eq!(
            scoped_cleanup(Cleanup::Reaped, failed.clone()),
            Cleanup::Unknown("systemctl timed out".to_owned())
        );
        assert_eq!(scoped_cleanup(Cleanup::Reaped, Ok(())), Cleanup::Reaped);
        assert_eq!(
            scoped_cleanup(Cleanup::Unknown("late".to_owned()), failed),
            Cleanup::Unknown("late".to_owned())
        );
    }

    fn sh(script: &str) -> Vec<std::ffi::OsString> {
        vec!["/bin/sh".into(), "-c".into(), script.into()]
    }

    #[tokio::test]
    async fn a_stalled_manager_is_cut_off_at_the_bound() {
        let started = std::time::Instant::now();
        let error = run(&sh("sleep 5"), Duration::from_millis(100))
            .await
            .unwrap_err();

        assert!(error.contains("did not finish"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[tokio::test]
    async fn a_missing_program_is_an_error_not_a_success() {
        let argv = vec!["/nonexistent/systemctl".into()];

        assert!(run(&argv, BOUND).await.unwrap_err().contains("cannot run"));
    }

    #[tokio::test]
    async fn the_exit_status_and_output_come_back() {
        let output = run(&sh("echo unit; exit 5"), BOUND).await.unwrap();

        assert_eq!(output.status.code(), Some(5));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "unit\n");
    }

    #[test]
    fn only_success_or_an_unloaded_unit_counts_as_gone() {
        let exit = |code: i32| std::process::ExitStatus::from_raw(code << 8);

        assert!(judged(&exit(0)).is_ok());
        assert!(judged(&exit(5)).is_ok());
        assert!(judged(&exit(1)).is_err());
        assert!(judged(&std::process::ExitStatus::from_raw(9)).is_err());
    }
}
