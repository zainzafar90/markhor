use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const DEADLINE: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub program: &'static str,
    pub args: Vec<String>,
}

pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub type Runner<'a> = &'a dyn Fn(&Cmd) -> Result<Out, String>;

/* fixed argv, no shell, bounded wait */
pub fn run_cmd(cmd: &Cmd) -> Result<Out, String> {
    let mut command = Command::new(cmd.program);

    command
        .args(&cmd.args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let child = command
        .spawn()
        .map_err(|error| format!("cannot run {}: {error}", cmd.program))?;
    let (sender, receiver) = mpsc::channel();

    std::thread::spawn(move || {
        if sender.send(child.wait_with_output()).is_err() {
            tracing::debug!("service command finished after the deadline");
        }
    });

    match receiver.recv_timeout(DEADLINE) {
        Ok(Ok(output)) => Ok(Out {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }),
        Ok(Err(error)) => Err(format!("{} failed: {error}", cmd.program)),
        Err(RecvTimeoutError::Timeout) => Err(format!(
            "{} did not answer within {}s",
            cmd.program,
            DEADLINE.as_secs()
        )),
        Err(RecvTimeoutError::Disconnected) => Err(format!("{} reader stopped", cmd.program)),
    }
}
