use std::path::Path;
use std::sync::Arc;

use clap::Parser;
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_server::{Cli, CliCommand, run_admin};

use crate::support::client::Client;
use crate::support::server::TestServer;

/* a hub server forwarding to one peer, the mac */
pub struct Hub {
    pub hub: TestServer,
    pub mac: TestServer,
}

impl Hub {
    pub fn start(root: &Path, mac_adapter: Arc<FakeAdapter>) -> Self {
        Self::start_with(root, FakeAdapter::new(Barriers::new()), mac_adapter)
    }

    /* both agents are the caller's, so a test can script either machine */
    pub fn start_with(
        root: &Path,
        hub_adapter: Arc<FakeAdapter>,
        mac_adapter: Arc<FakeAdapter>,
    ) -> Self {
        let mac = TestServer::start(&root.join("mac"), mac_adapter);
        let hub = TestServer::start(&root.join("hub"), hub_adapter);

        pair_peer(root, &hub, "mac", &mac);

        Self { hub, mac }
    }

    /* every path goes to the mac through the hub */
    pub fn through(&self, peer: &str) -> Client {
        Client {
            prefix: format!("/v1/peers/{peer}"),
            ..self.hub.client()
        }
    }
}

pub fn device_id(server: &TestServer, name: &str) -> String {
    let listed = markhor(&["device", "list", "--data-dir", dir(&server.data_dir)]).unwrap();

    listed
        .lines()
        .find(|line| line.split('\t').nth(1) == Some(name))
        .and_then(|line| line.split('\t').next())
        .unwrap()
        .to_owned()
}

pub fn mint(server: &TestServer, name: &str, extra: &[&str]) -> String {
    let mut args = vec!["device", "add", name];

    args.extend_from_slice(extra);
    args.extend_from_slice(&["--data-dir", dir(&server.data_dir)]);

    markhor(&args).unwrap()
}

/* a client holding a fresh hub-marked device token, as a hub's calls do */
pub fn hub_client(server: &TestServer, name: &str) -> Client {
    let args = [
        "device",
        "add",
        name,
        "--hub",
        "--data-dir",
        dir(&server.data_dir),
    ];

    Client {
        token: Some(markhor(&args).unwrap()),
        ..server.client()
    }
}

/* teaches the hub a machine's address and a fresh token, e.g. after a restart */
pub fn pair_peer(root: &Path, hub: &TestServer, name: &str, server: &TestServer) {
    let args = [
        "device",
        "add",
        "hub",
        "--hub",
        "--data-dir",
        dir(&server.data_dir),
    ];
    let token = markhor(&args).unwrap();

    add_peer(root, hub, name, &format!("http://{}", server.addr), &token);
}

pub fn add_peer(root: &Path, hub: &TestServer, name: &str, url: &str, token: &str) {
    let token_file = root.join(format!("{name}.token"));

    std::fs::write(&token_file, token).unwrap();

    let data_dir = dir(&hub.data_dir);
    let token_file = dir(&token_file);
    let args = [
        "peer",
        "add",
        name,
        url,
        "--token-file",
        token_file,
        "--data-dir",
        data_dir,
    ];

    markhor(&args).unwrap();
}

/* runs one admin command in process */
pub fn markhor(args: &[&str]) -> Result<String, String> {
    let cli = Cli::try_parse_from(std::iter::once("markhor").chain(args.iter().copied()))
        .map_err(|error| error.to_string())?;

    match cli.command {
        CliCommand::Admin(command) => run_admin(command),
        CliCommand::Serve(_) => Err("not an admin command".to_owned()),
    }
}

pub fn dir(path: &Path) -> &str {
    path.to_str().unwrap()
}
