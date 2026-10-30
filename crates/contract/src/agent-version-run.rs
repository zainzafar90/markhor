use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

/* a version line is short; the rest is noise */
const OUTPUT_CAP: u64 = 4096;

/* one deadline covers the run and the read; a held pipe cannot outlast it */
pub fn run_version(binary: &Path, deadline: Duration) -> Result<String, String> {
    let deadline = Instant::now() + deadline;
    let mut command = Command::new(binary);

    command
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = crate::executable_spawn::spawn(|| command.spawn(), deadline)
        .map_err(|error| format!("could not run {} --version: {error}", binary.display()))?;
    let Some(stdout) = child.stdout.take() else {
        reap(&mut child);

        return Err(format!("{} --version has no output pipe", binary.display()));
    };
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let read = stdout
            .take(OUTPUT_CAP)
            .read_to_end(&mut bytes)
            .map(|_| bytes);

        if sender.send(read).is_err() {
            tracing::debug!("version output arrived after the deadline");
        }
    });

    let outcome = receiver.recv_timeout(deadline.saturating_duration_since(Instant::now()));

    reap(&mut child);

    match outcome {
        Ok(Ok(bytes)) => Ok(String::from_utf8_lossy(&bytes).trim().to_owned()),
        Ok(Err(error)) => Err(format!("{} --version output: {error}", binary.display())),
        Err(RecvTimeoutError::Timeout) => Err(format!("{} --version timed out", binary.display())),
        Err(RecvTimeoutError::Disconnected) => Err(format!(
            "{} --version output reader stopped",
            binary.display()
        )),
    }
}

fn reap(child: &mut std::process::Child) {
    if let Err(error) = child.kill() {
        tracing::debug!(%error, "version process already gone");
    }

    if let Err(error) = child.wait() {
        tracing::debug!(%error, "version process not reaped");
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::Instant;

    use super::*;

    fn script(dir: &Path, body: &str) -> PathBuf {
        let path = dir.join("agent");

        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        path
    }

    #[test]
    fn a_version_line_is_read_and_trimmed() {
        let dir = tempfile::tempdir().unwrap();
        let binary = script(dir.path(), "echo 'agent 1.2.3'");

        assert_eq!(
            run_version(&binary, Duration::from_secs(5)).as_deref(),
            Ok("agent 1.2.3")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_version_probe_waits_for_an_executable_writer_to_close() {
        let dir = tempfile::tempdir().unwrap();
        let binary = script(dir.path(), "echo 'agent 1.2.3'");
        let writer = std::fs::OpenOptions::new()
            .write(true)
            .open(&binary)
            .unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            drop(writer);
        });
        let found = run_version(&binary, Duration::from_secs(2));

        release.join().unwrap();
        assert_eq!(found.as_deref(), Ok("agent 1.2.3"));
    }

    #[test]
    fn a_descendant_holding_stdout_open_cannot_outlast_the_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let binary = script(dir.path(), "echo 1.2.3\nsleep 8 &");
        let started = Instant::now();
        let result = run_version(&binary, Duration::from_millis(300));

        assert!(result.is_err(), "{result:?}");
        assert!(started.elapsed() < Duration::from_secs(4));
    }

    #[test]
    fn output_is_capped_instead_of_buffered_without_end() {
        let dir = tempfile::tempdir().unwrap();
        let binary = script(dir.path(), "head -c 3000000 /dev/zero | tr '\\0' 'a'");
        let reported = run_version(&binary, Duration::from_secs(5)).unwrap();

        assert_eq!(reported.len() as u64, OUTPUT_CAP);
    }
}
