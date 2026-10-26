use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use axum::http::HeaderValue;
use zenro_adapter_fake::FakeAdapter;
use zenro_contract::adapter::Adapter;
use zenro_contract::harness::Harness;
use zenro_server::{
    Adapters, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots, start_server,
};

use crate::support::client::Client;

enum Stop {
    Crash,
    Graceful,
}

/* own runtime, so a crash drops every task */
pub struct TestServer {
    pub addr: SocketAddr,
    pub token: String,
    pub data_dir: PathBuf,
    stop: Option<mpsc::Sender<Stop>>,
    thread: Option<JoinHandle<()>>,
}

impl TestServer {
    pub fn start(data_dir: &Path, adapter: Arc<FakeAdapter>) -> Self {
        Self::start_with(data_dir, adapter, Vec::new(), None)
    }

    pub fn start_with(
        data_dir: &Path,
        adapter: Arc<FakeAdapter>,
        dev_origins: Vec<&'static str>,
        web_dir: Option<&Path>,
    ) -> Self {
        let barriers = adapter.barriers();
        let adapters = Adapters::new(vec![(Harness::Fake, adapter as Arc<dyn Adapter>)]).unwrap();

        Self::start_config(
            data_dir,
            adapters,
            barriers,
            dev_origins,
            web_dir,
            RECONCILE_TIMEOUT,
            false,
        )
    }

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
            true,
        )
    }

    pub fn start_reconcile_timeout(
        data_dir: &Path,
        adapter: Arc<FakeAdapter>,
        timeout: Duration,
    ) -> Self {
        let barriers = adapter.barriers();
        let adapters = Adapters::new(vec![(Harness::Fake, adapter as Arc<dyn Adapter>)]).unwrap();

        Self::start_config(
            data_dir,
            adapters,
            barriers,
            Vec::new(),
            None,
            timeout,
            false,
        )
    }

    /* each fake stands in for one harness */
    pub fn start_harnesses(data_dir: &Path, fakes: Vec<(Harness, Arc<FakeAdapter>)>) -> Self {
        let barriers = fakes[0].1.barriers();
        let entries = fakes
            .into_iter()
            .map(|(harness, fake)| (harness, fake as Arc<dyn Adapter>))
            .collect();

        Self::start_config(
            data_dir,
            Adapters::new(entries).unwrap(),
            barriers,
            Vec::new(),
            None,
            RECONCILE_TIMEOUT,
            false,
        )
    }

    fn start_config(
        data_dir: &Path,
        adapters: Adapters,
        barriers: Arc<zenro_adapter_fake::Barriers>,
        dev_origins: Vec<&'static str>,
        web_dir: Option<&Path>,
        reconcile_timeout: Duration,
        allow_public_bind: bool,
    ) -> Self {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
            .with_test_writer()
            .try_init();
        let home = data_dir.join("home");

        crate::support::lock_wait::wait_for_free_lock(data_dir);
        std::fs::create_dir_all(&home).unwrap();

        let (ready_tx, ready_rx) = mpsc::channel();
        let (stop_tx, stop_rx) = mpsc::channel();
        let config = ServerConfig {
            bind: "127.0.0.1:0".parse().unwrap(),
            data_dir: data_dir.to_path_buf(),
            web_dir: web_dir.map(Path::to_path_buf),
            dev_origins: dev_origins
                .into_iter()
                .map(HeaderValue::from_static)
                .collect(),
            barriers,
            adapters,
            reconcile_timeout,
            roots: WorkspaceRoots::resolve(&home, None).unwrap(),
            terminal: TerminalConfig {
                shell: PathBuf::from("/bin/sh"),
                env: vec![
                    (OsString::from("PATH"), OsString::from("/usr/bin:/bin")),
                    (OsString::from("HOME"), home.clone().into_os_string()),
                ],
                public_bind: allow_public_bind,
            },
        };
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap();
            let server = runtime.block_on(start_server(config)).unwrap();

            ready_tx
                .send((server.addr, server.token().to_owned()))
                .unwrap();

            match stop_rx.recv().unwrap_or(Stop::Crash) {
                Stop::Crash => runtime.shutdown_timeout(Duration::from_secs(5)),
                Stop::Graceful => {
                    runtime.block_on(server.shutdown());
                    runtime.shutdown_timeout(Duration::from_secs(5));
                }
            }
        });
        let (addr, token) = ready_rx.recv_timeout(Duration::from_secs(20)).unwrap();

        Self {
            addr,
            token,
            data_dir: data_dir.to_path_buf(),
            stop: Some(stop_tx),
            thread: Some(thread),
        }
    }

    pub fn client(&self) -> Client {
        Client {
            addr: self.addr,
            token: Some(self.token.clone()),
            prefix: String::new(),
        }
    }

    pub fn anonymous(&self) -> Client {
        Client {
            addr: self.addr,
            token: None,
            prefix: String::new(),
        }
    }

    pub fn crash(mut self) {
        self.halt(Stop::Crash);
    }

    pub fn stop(mut self) {
        self.halt(Stop::Graceful);
    }

    fn halt(&mut self, how: Stop) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(how);
        }

        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.halt(Stop::Crash);
    }
}
