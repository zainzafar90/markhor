use std::collections::VecDeque;
use std::process::ExitStatus;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::io::{AsyncRead, BufReader};
use tokio::sync::watch;

use crate::stderr_line::{read_capped_line, was_cut};
use crate::stderr_redact::redact_line;

const KEEP_LINES: usize = 12;
const KEEP_LINE_CHARS: usize = 300;

/* the agent's last stderr lines, secrets redacted */
#[derive(Debug, Clone)]
pub struct StderrTail {
    lines: Arc<Mutex<VecDeque<String>>>,
    /* true once the drain reached EOF */
    drained: Arc<watch::Sender<bool>>,
}

impl Default for StderrTail {
    fn default() -> Self {
        Self {
            lines: Arc::default(),
            drained: Arc::new(watch::channel(false).0),
        }
    }
}

impl StderrTail {
    /* bounded: detached tools may hold stderr open */
    pub async fn settled(&self, within: Duration) {
        let mut drained = self.drained.subscribe();

        if tokio::time::timeout(within, drained.wait_for(|done| *done))
            .await
            .is_err()
        {
            tracing::debug!("agent stderr still open after its exit");
        }
    }

    pub fn push(&self, line: &str) {
        if let Some(kept) = kept_head(line) {
            self.keep(kept);
        }
    }

    fn push_cut(&self, line: &str) {
        if let Some(mut kept) = kept_head(line) {
            if !kept.ends_with('…') {
                kept.push('…');
            }

            self.keep(kept);
        }
    }

    fn keep(&self, kept: String) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        if lines.len() == KEEP_LINES {
            lines.pop_front();
        }

        lines.push_back(kept);
    }

    /* None: the agent wrote no stderr */
    pub fn text(&self) -> Option<String> {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        if lines.is_empty() {
            return None;
        }

        Some(lines.iter().cloned().collect::<Vec<_>>().join("\n"))
    }

    pub fn explain(&self, error: &str) -> String {
        match self.text() {
            Some(tail) => format!("{error}\n\nagent stderr:\n{tail}"),
            None => error.to_owned(),
        }
    }
}

/* lossy lines; a bad byte never stops draining */
pub async fn drain_stderr<R: AsyncRead + Unpin>(stderr: R, tail: StderrTail, agent: &'static str) {
    read_lines(stderr, &tail, agent).await;
    tail.drained.send_replace(true);
}

async fn read_lines<R: AsyncRead + Unpin>(stderr: R, tail: &StderrTail, agent: &'static str) {
    let mut reader = BufReader::new(stderr);
    let mut line = Vec::new();

    loop {
        match read_capped_line(&mut reader, &mut line).await {
            Ok(false) => return,
            Ok(true) => {
                tracing::debug!(agent, bytes = line.len(), "agent stderr line");

                match was_cut(&line) {
                    true => tail.push_cut(&String::from_utf8_lossy(whole_chars(&line))),
                    false => tail.push(&String::from_utf8_lossy(&line)),
                }
            }
            Err(error) => {
                tracing::debug!(agent, %error, "agent stderr read failed");

                return;
            }
        }
    }
}

/* byte cut may split the last character */
fn whole_chars(line: &[u8]) -> &[u8] {
    let split = line
        .utf8_chunks()
        .last()
        .map_or(0, |chunk| chunk.invalid().len());

    &line[..line.len() - split]
}

fn kept_head(line: &str) -> Option<String> {
    let line = line.trim_end();

    if line.trim().is_empty() {
        return None;
    }

    let redacted = redact_line(line);
    let mut kept: String = redacted.chars().take(KEEP_LINE_CHARS).collect();

    if kept.len() < redacted.len() {
        kept.push('…');
    }

    Some(kept)
}

pub fn exit_text(status: Option<ExitStatus>) -> String {
    use std::os::unix::process::ExitStatusExt;

    let Some(status) = status else {
        return "exit status unknown".to_owned();
    };

    if let Some(code) = status.code() {
        return format!("exited with status {code}");
    }

    match status.signal() {
        Some(signal) => format!("killed by signal {signal}"),
        None => "exit status unknown".to_owned(),
    }
}

#[cfg(test)]
#[path = "stderr-tail-log-tests.rs"]
mod log_tests;

#[cfg(test)]
#[path = "stderr-tail-tests.rs"]
mod tests;
