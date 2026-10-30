use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

use markhor_contract::adapter::AdapterError;

pub const CHILD_DIRECTIVE: &str = "[fake:child]";

/* a real process group a crash leaves behind */
pub struct ChildGroup {
    child: Child,
}

impl ChildGroup {
    pub fn spawn() -> Result<Self, AdapterError> {
        let child = Command::new("sleep")
            .arg("300")
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| AdapterError::Spawn(format!("fake child: {error}")))?;

        Ok(Self { child })
    }

    pub fn group(&self) -> u32 {
        self.child.id()
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /* the leader is the group's only member */
    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
