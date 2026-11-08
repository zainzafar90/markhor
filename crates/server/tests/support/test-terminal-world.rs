use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_server::{Adapters, RECONCILE_TIMEOUT, TerminalConfig};

use crate::support::client::Client;
use crate::support::hub::{dir, markhor};
use crate::support::server::TestServer;
use crate::support::server_launch::Launch;
use crate::support::terminal::{Shell, Watch};

pub fn server(root: &tempfile::TempDir) -> TestServer {
    TestServer::start(root.path(), FakeAdapter::new(Barriers::new()))
}

/* a paired device token and its id */
pub struct Device {
    pub id: String,
    pub client: Client,
}

pub fn device(server: &TestServer, name: &str) -> Device {
    let data_dir = dir(&server.data_dir);
    let token = markhor(&["device", "add", name, "--data-dir", data_dir]).unwrap();
    let listed = markhor(&["device", "list", "--data-dir", data_dir]).unwrap();
    let id = listed
        .lines()
        .find(|line| line.contains(&format!("\t{name}\t")))
        .and_then(|line| line.split('\t').next())
        .unwrap()
        .to_owned();

    Device {
        id,
        client: Client {
            token: Some(token),
            ..server.client()
        },
    }
}

/* device with terminal switch on; host has none */
pub fn terminal_client(server: &TestServer) -> Client {
    let allowed = device(server, "terminal");

    switch(server, &allowed, "on");

    allowed.client
}

pub fn switch(server: &TestServer, device: &Device, state: &str) {
    let data_dir = dir(&server.data_dir);

    markhor(&[
        "device",
        "terminal",
        &device.id,
        state,
        "--data-dir",
        data_dir,
    ])
    .unwrap();
}

/* preview is off for a new device */
pub fn preview_switch(server: &TestServer, device: &Device, state: &str) {
    markhor(&[
        "device",
        "preview",
        &device.id,
        state,
        "--data-dir",
        dir(&server.data_dir),
    ])
    .unwrap();
}

/* starts a background job and returns its pid */
pub async fn start_job(client: &Client, shell: &mut Shell, watch: &mut Watch) -> libc::pid_t {
    shell.type_text(client, "sleep 999 & echo job=$!\n").await;

    let deadline = Instant::now() + Duration::from_secs(20);

    loop {
        let seen = watch.until("job=").await;
        let pid = seen
            .lines()
            .filter_map(|line| line.split_once("job=").map(|(_, digits)| digits.trim()))
            .find_map(|digits| digits.parse().ok());

        if let Some(pid) = pid {
            return pid;
        }

        assert!(
            Instant::now() < deadline,
            "the shell never printed its job: {seen}"
        );

        /* typed echo matched first; wait for real line */
        watch.frame(Duration::from_secs(2)).await;
    }
}

pub async fn gone(pid: libc::pid_t) -> bool {
    for _ in 0..60 {
        if !crate::support::process::alive(pid) {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

pub fn files_under(dir: &Path, found: &mut Vec<Vec<u8>>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();

        if path.is_dir() {
            files_under(&path, found);
        } else if let Ok(bytes) = std::fs::read(&path) {
            found.push(bytes);
        }
    }
}

/* true if stream closes itself within the limit */
pub async fn stream_ends_within(watch: &mut Watch, limit: Duration) -> bool {
    let started = Instant::now();

    while started.elapsed() < limit {
        let asked = Instant::now();

        if watch.frame(Duration::from_secs(1)).await.is_none()
            && asked.elapsed() < Duration::from_millis(900)
        {
            return true;
        }
    }

    false
}

/* fixed shell and env; rc files never matter */
pub fn test_terminal(home: &Path, public_bind: bool) -> TerminalConfig {
    TerminalConfig {
        shell: PathBuf::from("/bin/sh"),
        env: vec![
            (OsString::from("PATH"), OsString::from("/usr/bin:/bin")),
            (OsString::from("HOME"), home.as_os_str().to_owned()),
        ],
        public_bind,
    }
}

impl TestServer {
    /* as if started with --allow-public-bind */
    pub fn start_public_bind(data_dir: &Path, adapter: Arc<FakeAdapter>) -> Self {
        let barriers = adapter.barriers();
        let adapters = Adapters::new(vec![(Harness::Fake, adapter as Arc<dyn Adapter>)]).unwrap();

        Self::start_config(
            data_dir,
            adapters,
            barriers,
            Vec::new(),
            None,
            RECONCILE_TIMEOUT,
            Launch::public_bind(),
        )
    }
}
