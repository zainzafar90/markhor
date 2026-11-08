use std::sync::Arc;

use markhor_contract::agent_input_limits::{InputOverload, QueueLoad};
use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::sync::{mpsc, oneshot};

type Line = (String, Option<oneshot::Sender<bool>>);

pub struct StdinLink {
    lines: Option<mpsc::UnboundedSender<Line>>,
    load: Arc<QueueLoad>,
    /* acks the latest prompt only */
    pub written: oneshot::Receiver<bool>,
}

impl StdinLink {
    /* placeholder while a driver holds it */
    pub fn closed() -> Self {
        let (_, written) = oneshot::channel();

        Self {
            lines: None,
            load: Arc::default(),
            written,
        }
    }

    pub fn send(&self, line: String) {
        self.push(line, None);
    }

    /* acks true once the line is flushed */
    pub fn send_tracked(&self, line: String, written: oneshot::Sender<bool>) {
        self.push(line, Some(written));
    }

    pub fn prompt(&mut self, line: String) {
        let (written, receiver) = oneshot::channel();

        self.written = receiver;
        self.push(line, Some(written));
    }

    /* steers only; control lines always go through */
    pub fn room_for(&self, len: usize) -> Result<(), InputOverload> {
        self.load.check(len)
    }

    /* returns once a control reply of len fits */
    pub async fn room(&self, len: usize) {
        if self.lines.is_some() {
            self.load.room(len).await;
        }
    }

    pub fn close(&mut self) {
        self.lines = None;
    }

    fn push(&self, line: String, written: Option<oneshot::Sender<bool>>) {
        let Some(lines) = &self.lines else {
            return;
        };

        let len = line.len() + 1;

        self.load.queued(len);

        if lines.send((line, written)).is_err() {
            self.load.flushed(len);
            tracing::debug!("claude stdin already closed");
        }
    }
}

/* stdin stays open until the link closes */
pub fn spawn_writer(mut stdin: ChildStdin) -> StdinLink {
    let (lines_tx, mut lines_rx) = mpsc::unbounded_channel::<Line>();
    let (_, unprompted) = oneshot::channel();
    let load = Arc::<QueueLoad>::default();
    let flushed = load.clone();
    let closing = load.clone();

    tokio::spawn(async move {
        while let Some((line, written)) = lines_rx.recv().await {
            let result = write_line(&mut stdin, &line).await;

            flushed.flushed(line.len() + 1);

            if let Some(written) = written
                && written.send(result.is_ok()).is_err()
            {
                tracing::debug!("claude prompt ack had no listener");
            }

            if let Err(error) = result {
                tracing::warn!(%error, "claude stdin write failed");

                break;
            }
        }

        closing.close();
    });

    StdinLink {
        lines: Some(lines_tx),
        load,
        written: unprompted,
    }
}

async fn write_line(stdin: &mut ChildStdin, line: &str) -> std::io::Result<()> {
    stdin.write_all(line.as_bytes()).await?;
    stdin.write_all(b"\n").await?;
    stdin.flush().await
}

#[cfg(test)]
#[path = "claude-stdin-tests.rs"]
mod tests;
