use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

pub mod approval;
pub mod controller;
#[path = "controller-scenario.rs"]
pub mod controller_scenario;
mod process;
pub use process::wait_for_exit;

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

pub struct CounterHome {
    pub directory: PathBuf,
    pub counter: PathBuf,
}

impl CounterHome {
    pub fn new() -> Self {
        let unique = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let directory =
            std::env::temp_dir().join(format!("zenro-fake-test-{}-{unique}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let counter = directory.join("counter");
        Self { directory, counter }
    }

    pub fn value(&self) -> u64 {
        fs::read_to_string(&self.counter)
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    }
}

impl Drop for CounterHome {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

pub fn command(counter: &Path, seed: u64) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zenro-fake-provider"));
    command.args(["--seed", &seed.to_string(), "--counter"]);
    command.arg(counter);
    command
}

fn lines(stream: impl std::io::Read + Send + 'static) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines() {
            if sender.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    receiver
}

pub struct Fixture {
    child: Child,
    events: Receiver<String>,
    diagnostics: Receiver<String>,
}

impl Fixture {
    pub fn spawn(home: &CounterHome, seed: u64) -> Self {
        let mut child = command(&home.counter, seed)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let events = lines(child.stdout.take().unwrap());
        let diagnostics = lines(child.stderr.take().unwrap());
        let fixture = Self {
            child,
            events,
            diagnostics,
        };
        assert_eq!(fixture.diagnostic(), format!("fixture.ready seed={seed}"));
        fixture
    }

    pub fn send(&mut self, command: &str) {
        let input = self.child.stdin.as_mut().unwrap();
        writeln!(input, "{command}").unwrap();
        input.flush().unwrap();
    }

    pub fn event(&self) -> String {
        self.events.recv_timeout(Duration::from_secs(3)).unwrap()
    }

    pub fn diagnostic(&self) -> String {
        self.diagnostics
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
    }

    pub fn barrier(&self, name: &str) -> String {
        let line = self.diagnostic();
        assert!(
            line.starts_with(&format!("fixture.barrier {name} ")),
            "{line}"
        );
        line
    }

    pub fn no_event(&mut self) {
        assert!(matches!(
            self.events.recv_timeout(Duration::from_millis(80)),
            Err(RecvTimeoutError::Timeout)
        ));
        assert!(self.child.try_wait().unwrap().is_none());
    }

    pub fn remaining_events(&self) -> Vec<String> {
        let mut events = Vec::new();
        loop {
            match self.events.recv_timeout(Duration::from_secs(3)) {
                Ok(event) => events.push(event),
                Err(RecvTimeoutError::Disconnected) => return events,
                Err(RecvTimeoutError::Timeout) => panic!("event reader did not finish"),
            }
        }
    }

    pub fn wait(&mut self) -> ExitStatus {
        wait_for_exit(&mut self.child)
    }

    pub fn kill(&mut self) -> ExitStatus {
        self.child.kill().unwrap();
        self.child.wait().unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
