#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tempfile::TempDir;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin, Command};

use support::agent_crash::adapter_fixture;
use support::binary::spawn_zenro_with;

struct FakeGroup(u32);

impl Drop for FakeGroup {
    fn drop(&mut self) {
        if self.0 == 0 {
            return;
        }

        let group = i32::try_from(self.0).unwrap();
        let sent = unsafe { libc::killpg(group, libc::SIGKILL) };

        if sent != 0 {
            assert_eq!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::ESRCH)
            );
        }
    }
}

async fn hanging_fake(
    harness: &str,
    root: &Path,
    registry: Option<&Path>,
) -> (Child, ChildStdin, FakeGroup) {
    let prefix = format!("FAKE_{}", harness.to_uppercase());
    let binary = adapter_fixture(&format!("adapter-{harness}"), &format!("fake-{harness}.sh"));
    let mut command = Command::new(binary);

    if let Some(registry) = registry {
        command.env("ZENRO_TEST_FAKE_GROUPS", registry);
    }

    let mut child = command
        .current_dir(root)
        .env(format!("{prefix}_LOG_DIR"), root)
        .env(format!("{prefix}_MODE"), "hang")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let group = FakeGroup(child.id().unwrap());
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"{}\n").await.unwrap();

    tokio::time::timeout(Duration::from_secs(5), async {
        while !root.join("pid").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    (child, stdin, group)
}

async fn exits_on_eof(harness: &str) {
    let root = TempDir::new().unwrap();
    let (mut child, stdin, mut group) = hanging_fake(harness, root.path(), None).await;

    drop(stdin);

    tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .expect("fake kept running after stdin closed")
        .unwrap();

    group.0 = 0;
}

async fn teardown_kills_group(harness: &str) {
    let data = TempDir::new().unwrap();
    let root = TempDir::new().unwrap();
    let mut server = spawn_zenro_with(data.path(), &["--harness", "fake"], &[]).await;
    let (mut child, _stdin, mut group) =
        hanging_fake(harness, root.path(), Some(server.fake_groups.path())).await;

    server.child.kill().await.unwrap();
    drop(server);

    tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .expect("server teardown left a fake process group behind")
        .unwrap();

    group.0 = 0;
}

async fn exits_with_parent(harness: &str) {
    let root = TempDir::new().unwrap();
    let prefix = format!("FAKE_{}", harness.to_uppercase());
    let binary = adapter_fixture(&format!("adapter-{harness}"), &format!("fake-{harness}.sh"));
    let mut parent = Command::new("python3")
        .args(["-c", "import subprocess,sys; subprocess.Popen(sys.argv[1:], stdin=sys.stdin, start_new_session=True).wait()"])
        .arg(binary)
        .current_dir(root.path())
        .env(format!("{prefix}_LOG_DIR"), root.path())
        .env(format!("{prefix}_MODE"), "hang")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();

    parent
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"{}\n")
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !root.path().join("pid").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let pid = std::fs::read_to_string(root.path().join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let mut group = FakeGroup(pid);

    parent.kill().await.unwrap();
    support::recovery::wait_gone(pid).await;
    group.0 = 0;
}

#[tokio::test]
async fn claude_fake_exits_when_stdin_closes() {
    exits_on_eof("claude").await;
}

#[tokio::test]
async fn codex_fake_exits_when_stdin_closes() {
    exits_on_eof("codex").await;
}

#[tokio::test]
async fn pi_fake_exits_when_stdin_closes() {
    exits_on_eof("pi").await;
}

#[tokio::test]
async fn killed_server_teardown_leaves_no_claude_fake() {
    teardown_kills_group("claude").await;
}

#[tokio::test]
async fn killed_server_teardown_leaves_no_codex_fake() {
    teardown_kills_group("codex").await;
}

#[tokio::test]
async fn killed_server_teardown_leaves_no_pi_fake() {
    teardown_kills_group("pi").await;
}

#[tokio::test]
async fn claude_fake_exits_when_its_parent_dies_with_stdin_open() {
    exits_with_parent("claude").await;
}

#[tokio::test]
async fn codex_fake_exits_when_its_parent_dies_with_stdin_open() {
    exits_with_parent("codex").await;
}

#[tokio::test]
async fn pi_fake_exits_when_its_parent_dies_with_stdin_open() {
    exits_with_parent("pi").await;
}
