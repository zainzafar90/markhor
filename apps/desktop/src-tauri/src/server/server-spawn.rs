use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::server::origin::{has_pair_token, origin_of};
use crate::shell::settings::{LocalServer, home};

const START_TIMEOUT: Duration = Duration::from_secs(20);
const SHELL_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Spawned {
    pub origin: String,
    /* holds #token=; navigation only, never logged */
    pub pair_url: String,
    pub child: Child,
}

pub fn server_log() -> Result<PathBuf, String> {
    Ok(home()?.join("Library/Logs/markhor/desktop-server.log"))
}

/* Finder apps get launchd's PATH; agents need user's */
fn login_path() -> Option<String> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_owned());
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        let output = Command::new(&shell)
            .args(["-ilc", "printf '%s' \"$PATH\""])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();

        let _ = sender.send(output);
    });

    match receiver.recv_timeout(SHELL_TIMEOUT) {
        Ok(Ok(output)) if output.status.success() => {
            let path = String::from_utf8_lossy(&output.stdout)
                .lines()
                .last()?
                .trim()
                .to_owned();

            (!path.is_empty()).then_some(path)
        }
        Ok(Ok(output)) => {
            log::warn!("login shell exited with {}; keeping PATH", output.status);
            None
        }
        Ok(Err(error)) => {
            log::warn!("cannot run the login shell: {error}; keeping PATH");
            None
        }
        Err(_) => {
            log::warn!(
                "login shell took over {} s; keeping PATH",
                SHELL_TIMEOUT.as_secs()
            );
            None
        }
    }
}

fn command(local: &LocalServer, log: &Path) -> Result<Command, String> {
    if !local.binary.is_file() {
        return Err(format!("no Markhor binary at {}", local.binary.display()));
    }

    if !local.web_dir.join("index.html").is_file() {
        return Err(format!("no web build at {}", local.web_dir.display()));
    }

    if let Some(dir) = log.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }

    let stderr = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|error| format!("cannot open {}: {error}", log.display()))?;

    let mut command = Command::new(&local.binary);

    command
        .args(["serve", "--bind", &local.bind, "--web-dir"])
        .arg(&local.web_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(stderr)
        /* own group: quit never signals it */
        .process_group(0);

    if let Some(dir) = &local.data_dir {
        command.arg("--data-dir").arg(dir);
    }

    if let Some(path) = login_path() {
        command.env("PATH", path);
    }

    for harness in &local.harnesses {
        command.args(["--harness", harness]);
    }

    Ok(command)
}

/* drain keeps the pipe open after the URL */
fn read_pair_url(stdout: ChildStdout) -> mpsc::Receiver<Option<String>> {
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let first = reader.read_line(&mut line).ok().filter(|read| *read > 0);

        let _ = sender.send(first.map(|_| line.trim().to_owned()));
        let _ = std::io::copy(&mut reader, &mut std::io::sink());
    });

    receiver
}

pub fn terminate(pid: u32) {
    let Ok(pid) = i32::try_from(pid) else {
        return;
    };

    /* SIGTERM keeps boot recovery clean */
    /* SAFETY: kill takes plain integers */
    if unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
        log::warn!(
            "SIGTERM to own server {pid} failed: {}",
            std::io::Error::last_os_error()
        );
    }
}

fn log_tail(log: &Path) -> String {
    let text = fs::read_to_string(log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().rev().take(3).collect();

    lines.into_iter().rev().collect::<Vec<_>>().join("\n")
}

pub fn start(local: &LocalServer) -> Result<Spawned, String> {
    let log = server_log()?;

    let mut child = command(local, &log)?
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", local.binary.display()))?;

    let stdout = child.stdout.take().ok_or("server stdout is missing")?;

    match read_pair_url(stdout).recv_timeout(START_TIMEOUT) {
        Ok(Some(line)) if has_pair_token(&line) => {
            let origin = origin_of(&line)?;

            log::info!("started own Markhor server {origin} (pid {})", child.id());
            Ok(Spawned {
                origin,
                pair_url: line,
                child,
            })
        }
        Ok(Some(_)) => {
            terminate(child.id());
            Err("Markhor printed no pairing link; stopped it".to_owned())
        }
        Ok(None) => {
            let _ = child.wait();
            Err(format!(
                "Markhor stopped before serving:\n{}",
                log_tail(&log)
            ))
        }
        Err(_) => {
            terminate(child.id());
            Err(format!(
                "Markhor did not start in {} s; see {}",
                START_TIMEOUT.as_secs(),
                log.display()
            ))
        }
    }
}
