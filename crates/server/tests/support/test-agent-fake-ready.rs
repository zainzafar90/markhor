use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin};

use super::fake_group::FakeGroup;

/* the pid is logged once the watchdog runs */
pub async fn prompted(child: &mut Child, root: &Path) -> (ChildStdin, FakeGroup) {
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"{}\n").await.unwrap();
    let pid = tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if let Some(pid) = std::fs::read_to_string(root.join("pid"))
                .ok()
                .and_then(|text| text.trim().parse().ok())
            {
                break pid;
            }

            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    (stdin, FakeGroup(pid))
}

#[cfg(test)]
mod tests {
    use std::process::Stdio;

    use tokio::process::Command;

    use super::prompted;

    #[tokio::test]
    async fn readiness_waits_for_the_pid_after_the_file_is_created() {
        let root = tempfile::tempdir().unwrap();

        std::fs::write(root.path().join("pid"), "").unwrap();

        let mut child = Command::new("/bin/sh")
            .args(["-c", "read -r prompt; while [ ! -f release ]; do sleep 0.01; done; echo $$ > pid; read -r hold"])
            .current_dir(root.path())
            .stdin(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let (stdin, group) = {
            let ready = prompted(&mut child, root.path());

            tokio::pin!(ready);
            tokio::select! {
                biased;
                _ = &mut ready => panic!("an empty file is not a pid"),
                () = tokio::task::yield_now() => {}
            }

            std::fs::write(root.path().join("release"), "go").unwrap();
            ready.await
        };

        assert_eq!(Some(group.0), child.id());
        drop(stdin);
        child.wait().await.unwrap();
    }
}
