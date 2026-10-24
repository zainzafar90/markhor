use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

use crate::support::client::Client;

pub struct Binary {
    pub child: Child,
    pub client: Client,
}

/* reads the printed open url for addr and token */
pub async fn spawn_zenro(data_dir: &Path) -> Binary {
    let mut child = Command::new(env!("CARGO_BIN_EXE_zenro"))
        .args([
            "serve",
            "--bind",
            "127.0.0.1:0",
            "--adapter",
            "fake",
            "--data-dir",
        ])
        .arg(data_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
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
        client: Client {
            addr: addr.parse().unwrap(),
            token: Some(token.to_owned()),
        },
    }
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
