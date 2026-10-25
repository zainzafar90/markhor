#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tempfile::TempDir;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin, Command};

use support::agent_crash::{adapter_fixture, wait_group_gone};
use support::binary::spawn_zenro_with;

struct FakeGroup(u32);

impl Drop for FakeGroup {
    fn drop(&mut self) {
        let group = i32::try_from(self.0).unwrap();
        let sent = unsafe { libc::killpg(group, libc::SIGKILL) };

        /* a just-emptied group can answer EPERM */
        let gone = [Some(libc::ESRCH), Some(libc::EPERM)];

        if sent != 0 {
            assert!(gone.contains(&std::io::Error::last_os_error().raw_os_error()));
        }
    }
}

fn fake_binary(harness: &str) -> PathBuf {
    adapter_fixture(&format!("adapter-{harness}"), &format!("fake-{harness}.sh"))
}

fn spawn_fake(mut command: Command, harness: &str, mode: &str, root: &Path) -> Child {
    let prefix = format!("FAKE_{}", harness.to_uppercase());

    command
        .current_dir(root)
        .env(format!("{prefix}_LOG_DIR"), root)
        .env(format!("{prefix}_MODE"), mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap()
}

/* the pid is logged once the watchdog runs */
async fn prompted(child: &mut Child, root: &Path) -> (ChildStdin, FakeGroup) {
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"{}\n").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while !root.join("pid").exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    let pid = std::fs::read_to_string(root.join("pid")).unwrap();

    (stdin, FakeGroup(pid.trim().parse().unwrap()))
}

async fn hanging_fake(
    harness: &str,
    root: &Path,
    registry: Option<&Path>,
) -> (Child, ChildStdin, FakeGroup) {
    let mut command = Command::new(fake_binary(harness));

    command
        .process_group(0)
        .envs(registry.map(|path| ("ZENRO_TEST_FAKE_GROUPS", path)));

    let mut child = spawn_fake(command, harness, "hang", root);
    let (stdin, group) = prompted(&mut child, root).await;

    (child, stdin, group)
}

async fn exits_on_eof(harness: &str) {
    let root = TempDir::new().unwrap();
    let (mut child, stdin, group) = hanging_fake(harness, root.path(), None).await;

    drop(stdin);

    tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .expect("fake kept running after stdin closed")
        .unwrap();
    wait_group_gone(group.0).await;
}

async fn teardown_kills_group(harness: &str) {
    let data = TempDir::new().unwrap();
    let root = TempDir::new().unwrap();
    let mut server = spawn_zenro_with(data.path(), &["--harness", "fake"], &[]).await;
    let (mut child, _stdin, group) =
        hanging_fake(harness, root.path(), Some(server.fake_groups.path())).await;

    server.child.kill().await.unwrap();
    drop(server);

    tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .expect("server teardown left a fake process group behind")
        .unwrap();
    wait_group_gone(group.0).await;
}

async fn exits_with_parent(harness: &str) {
    let root = TempDir::new().unwrap();
    let mut command = Command::new("python3");

    command
        .args(["-c", "import subprocess,sys; subprocess.Popen(sys.argv[1:], stdin=sys.stdin, start_new_session=True).wait()"])
        .arg(fake_binary(harness));

    let mut parent = spawn_fake(command, harness, "hang", root.path());
    let (_stdin, group) = prompted(&mut parent, root.path()).await;

    parent.kill().await.unwrap();
    wait_group_gone(group.0).await;
}

#[tokio::test]
async fn a_prompt_written_just_before_eof_is_still_read() {
    let root = TempDir::new().unwrap();
    let frames = adapter_fixture("adapter-claude", "frames/text-turn.jsonl");
    let mut command = Command::new(fake_binary("claude"));

    command.process_group(0).env("FAKE_CLAUDE_FRAMES", frames);

    let mut child = spawn_fake(command, "claude", "replay", root.path());
    let mut stdin = child.stdin.take().unwrap();

    stdin.write_all(b"{}\n").await.unwrap();
    drop(stdin);

    let status = tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .expect("fake hung after its prompt")
        .unwrap();

    assert!(status.success(), "{status}");
    assert_eq!(
        std::fs::read_to_string(root.path().join("stdin")).unwrap(),
        "{}\n"
    );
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
