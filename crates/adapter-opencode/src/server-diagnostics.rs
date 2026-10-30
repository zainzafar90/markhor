use std::process::ExitStatus;
use std::sync::{Arc, Mutex, PoisonError};

use markhor_contract::stderr_tail::{StderrTail, exit_text};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStderr;

/* why the server died: exit and stderr */
#[derive(Debug, Clone, Default)]
pub struct ServerDiagnostics {
    tail: StderrTail,
    exit: Arc<Mutex<Option<ExitStatus>>>,
}

impl ServerDiagnostics {
    pub fn exited(&self, status: Option<ExitStatus>) {
        *self.exit.lock().unwrap_or_else(PoisonError::into_inner) = status;
    }

    pub fn explain(&self, error: &str) -> String {
        let exit = *self.exit.lock().unwrap_or_else(PoisonError::into_inner);
        let error = match exit {
            Some(status) => format!("{error} (opencode serve {})", exit_text(Some(status))),
            None => error.to_owned(),
        };

        self.tail.explain(&error)
    }

    /* lossy lines; the password never reaches the tail */
    pub async fn drain(self, stderr: ChildStderr, password: String) {
        let mut reader = BufReader::new(stderr);
        let mut line = Vec::new();

        loop {
            line.clear();

            match reader.read_until(b'\n', &mut line).await {
                Ok(0) => return,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&line).replace(&password, "[redacted]");

                    tracing::debug!(bytes = text.len(), "opencode stderr line");
                    self.tail.push(&text);
                }
                Err(error) => {
                    tracing::debug!(%error, "opencode stderr read failed");

                    return;
                }
            }
        }
    }
}
