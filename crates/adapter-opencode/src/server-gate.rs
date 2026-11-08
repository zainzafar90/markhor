use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;

/* dropping it unopened makes the shell exit unstarted */
pub struct Gate(ChildStdin);

impl Gate {
    pub fn new(stdin: ChildStdin) -> Self {
        Self(stdin)
    }

    pub async fn open(mut self) -> Result<(), String> {
        self.0
            .write_all(b"\n")
            .await
            .map_err(|error| format!("could not release the OpenCode server: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use tokio::time::sleep;

    use super::*;
    use crate::launch::serve_command;

    fn script(dir: &Path) -> PathBuf {
        let path = dir.join("fake-serve");

        std::fs::write(&path, "#!/bin/sh\ntouch \"$(dirname \"$0\")/started\"\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();

        path
    }

    fn gated(dir: &Path) -> (tokio::process::Child, Gate) {
        let cwd = dir.to_str().unwrap();
        let mut child = serve_command(&script(dir), "pw", cwd).spawn().unwrap();
        let gate = Gate::new(child.stdin.take().unwrap());

        (child, gate)
    }

    #[tokio::test]
    async fn the_server_does_not_start_until_the_gate_opens() {
        let dir = tempfile::tempdir().unwrap();
        let (mut child, gate) = gated(dir.path());

        sleep(Duration::from_millis(300)).await;
        assert!(!dir.path().join("started").exists());
        assert!(child.try_wait().unwrap().is_none(), "still held");

        gate.open().await.unwrap();
        child.wait().await.unwrap();
        assert!(dir.path().join("started").exists());
    }

    #[tokio::test]
    async fn a_dropped_gate_means_the_server_never_starts() {
        let dir = tempfile::tempdir().unwrap();
        let (mut child, gate) = gated(dir.path());

        drop(gate);
        assert!(child.wait().await.unwrap().success());
        assert!(!dir.path().join("started").exists());
    }
}
