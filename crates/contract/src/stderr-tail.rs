use std::collections::VecDeque;
use std::process::ExitStatus;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::io::{AsyncRead, BufReader};
use tokio::sync::watch;

use crate::stderr_line::read_capped_line;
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
        let line = line.trim_end();

        if line.trim().is_empty() {
            return;
        }

        let redacted = redact_line(line);
        let mut kept: String = redacted.chars().take(KEEP_LINE_CHARS).collect();

        if kept.len() < redacted.len() {
            kept.push('…');
        }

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
                let text = String::from_utf8_lossy(&line);

                tracing::debug!(agent, bytes = text.len(), "agent stderr line");
                tail.push(&text);
            }
            Err(error) => {
                tracing::debug!(agent, %error, "agent stderr read failed");

                return;
            }
        }
    }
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
mod tests {
    use super::*;

    #[tokio::test]
    async fn invalid_utf8_never_stops_the_drain() {
        let bytes: &[u8] = b"first \xff\xfe line\nsecond line\n";
        let tail = StderrTail::default();

        drain_stderr(bytes, tail.clone(), "test").await;

        assert_eq!(
            tail.text().as_deref(),
            Some("first \u{fffd}\u{fffd} line\nsecond line")
        );
    }

    #[tokio::test]
    async fn a_huge_line_keeps_its_head_and_the_next_line_survives() {
        let mut bytes = vec![b'x'; 2 * 1024 * 1024];

        bytes.extend_from_slice(b"\nafter\n");

        let tail = StderrTail::default();

        drain_stderr(&bytes[..], tail.clone(), "test").await;

        let text = tail.text().unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], format!("{}…", "x".repeat(KEEP_LINE_CHARS)));
        assert_eq!(lines[1], "after");
    }

    #[test]
    fn only_a_cut_line_ends_with_the_clip_mark() {
        let tail = StderrTail::default();
        let full = "y".repeat(KEEP_LINE_CHARS);

        tail.push(&format!("{full}z"));
        tail.push(&full);

        assert_eq!(tail.text(), Some(format!("{full}…\n{full}")));
    }

    #[test]
    fn the_tail_keeps_only_the_last_lines() {
        let tail = StderrTail::default();

        for index in 0..20 {
            tail.push(&format!("line {index}"));
        }

        let text = tail.text().unwrap_or_default();

        assert_eq!(text.lines().count(), KEEP_LINES);
        assert!(text.starts_with("line 8"));
        assert_eq!(
            tail.explain("boom"),
            format!("boom\n\nagent stderr:\n{text}")
        );
        assert_eq!(StderrTail::default().explain("boom"), "boom");
    }
}
