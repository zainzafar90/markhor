use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use serde_json::Value;

use super::{CounterHome, lines, wait_for_exit};

pub struct Controller {
    child: Child,
    commands: Receiver<String>,
    diagnostics: Receiver<String>,
    path: PathBuf,
}

impl Controller {
    pub fn spawn(home: &CounterHome) -> Self {
        let path = home.directory.join("controller-state");
        let mut child = Self::command(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let commands = lines(child.stdout.take().unwrap());
        let diagnostics = lines(child.stderr.take().unwrap());
        let controller = Self {
            child,
            commands,
            diagnostics,
            path,
        };
        controller.barrier("ready");
        controller
    }

    pub fn command(home: &CounterHome) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_zenro-fixture-controller"));
        command
            .arg("--state")
            .arg(home.directory.join("controller-state"));
        command
    }

    pub fn send(&mut self, input: &str) {
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{input}").unwrap();
        stdin.flush().unwrap();
    }

    pub fn outbound(&self) -> String {
        self.commands.recv_timeout(Duration::from_secs(3)).unwrap()
    }

    pub fn barrier(&self, name: &str) {
        let line = self
            .diagnostics
            .recv_timeout(Duration::from_secs(3))
            .unwrap();
        assert_eq!(line, format!("controller.{name}"));
    }

    pub fn no_command(&mut self) {
        assert!(matches!(
            self.commands.recv_timeout(Duration::from_millis(80)),
            Err(RecvTimeoutError::Timeout)
        ));
        assert!(self.child.try_wait().unwrap().is_none());
    }

    pub fn state(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(&self.path).unwrap()).unwrap()
    }

    pub fn wait(&mut self) -> std::process::ExitStatus {
        wait_for_exit(&mut self.child)
    }

    pub fn finish(&mut self) {
        self.send("quit");
        assert!(self.wait().success());
        self.no_commands_through_eof();
    }

    pub fn no_commands_through_eof(&self) {
        assert!(matches!(
            self.commands.recv_timeout(Duration::from_secs(3)),
            Err(RecvTimeoutError::Disconnected)
        ));
    }

    pub fn kill(&mut self) {
        self.child.kill().unwrap();
        assert!(!self.child.wait().unwrap().success());
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
