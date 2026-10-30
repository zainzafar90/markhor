use std::ffi::OsStr;
use std::path::Path;
use std::process::{ExitStatus, Output, Stdio};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

use crate::support::client::Client;
use crate::support::fake_groups::FakeGroups;

pub struct Binary {
    pub child: Child,
    pub client: Client,
    pub fake_groups: FakeGroups,
}

fn markhor(data_dir: &Path, args: &[&str], envs: &[(&str, &Path)]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_markhor"));

    command
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data_dir)
        .args(args)
        .env("NO_COLOR", "1")
        /* fakes outlive a killed server, not the test */
        .env("MARKHOR_TEST_OWNER_PID", std::process::id().to_string())
        .kill_on_drop(true);

    for (name, value) in envs {
        command.env(name, value);
    }

    command
}

pub async fn spawn_markhor(data_dir: &Path) -> Binary {
    spawn_markhor_with(data_dir, &["--harness", "fake"], &[]).await
}

/* parses addr and token from the open url */
pub async fn spawn_markhor_with(data_dir: &Path, args: &[&str], envs: &[(&str, &Path)]) -> Binary {
    let fake_groups = FakeGroups::new();
    let mut child = markhor(data_dir, args, envs)
        .env("MARKHOR_TEST_FAKE_GROUPS", fake_groups.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();

    tokio::time::timeout(
        Duration::from_secs(20),
        BufReader::new(stdout).read_line(&mut line),
    )
    .await
    .unwrap()
    .unwrap();

    let rest = line.trim().strip_prefix("http://").expect("open url");
    let (addr, token) = rest.split_once("/#token=").expect("token in fragment");

    Binary {
        child,
        fake_groups,
        client: Client {
            addr: addr.parse().unwrap(),
            token: Some(token.to_owned()),
            prefix: String::new(),
        },
    }
}

/* for a server expected to refuse to start */
pub async fn markhor_exit(data_dir: &Path, args: &[&str]) -> (ExitStatus, String) {
    let output = markhor(data_dir, args, &[]).output();
    let output = tokio::time::timeout(Duration::from_secs(20), output)
        .await
        .expect("markhor exits on its own")
        .unwrap();

    (
        output.status,
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/* any subcommand, run to completion */
pub async fn markhor_cli<S: AsRef<OsStr>>(args: &[S]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_markhor"))
        .args(args)
        .env("NO_COLOR", "1")
        .kill_on_drop(true)
        .output();

    tokio::time::timeout(Duration::from_secs(20), output)
        .await
        .expect("markhor exits on its own")
        .unwrap()
}

pub async fn markhor_backup(dir: &Path, to: &Path) -> Output {
    let args: [&OsStr; 5] = [
        "backup".as_ref(),
        "--data-dir".as_ref(),
        dir.as_ref(),
        "--to".as_ref(),
        to.as_ref(),
    ];

    markhor_cli(&args).await
}

pub async fn markhor_restore(dir: &Path, from: &Path) -> Output {
    let args: [&OsStr; 5] = [
        "restore".as_ref(),
        "--data-dir".as_ref(),
        dir.as_ref(),
        "--from".as_ref(),
        from.as_ref(),
    ];

    markhor_cli(&args).await
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim().to_owned()
}

pub fn rss_kib(pid: u32) -> u64 {
    let output = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .unwrap();

    String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}
