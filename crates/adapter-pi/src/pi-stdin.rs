use std::sync::Arc;

use markhor_contract::agent_input_limits::{InputOverload, QueueLoad};
use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinSet;

type Line = (String, Option<oneshot::Sender<bool>>);

pub struct StdinLink {
    lines: Option<mpsc::UnboundedSender<Line>>,
    load: Arc<QueueLoad>,
}

impl StdinLink {
    pub fn send(&self, line: String) {
        self.push(line, None);
    }

    /* acks true once the line is flushed */
    pub fn send_tracked(&self, line: String, written: oneshot::Sender<bool>) {
        self.push(line, Some(written));
    }

    /* steers only; control lines always go through */
    pub fn room_for(&self, len: usize) -> Result<(), InputOverload> {
        self.load.check(len)
    }

    pub fn close(&mut self) {
        self.lines = None;
    }

    /* moves the open link out, leaving this closed */
    pub fn take(&mut self) -> Self {
        Self {
            lines: self.lines.take(),
            load: self.load.clone(),
        }
    }

    fn push(&self, line: String, written: Option<oneshot::Sender<bool>>) {
        let Some(lines) = &self.lines else {
            return;
        };

        let len = line.len() + 1;

        self.load.queued(len);

        if lines.send((line, written)).is_err() {
            self.load.flushed(len);
            tracing::debug!("pi stdin already closed");
        }
    }
}

/* stdin stays open until the link closes */
pub fn spawn_writer(mut stdin: ChildStdin, tasks: &mut JoinSet<()>) -> StdinLink {
    let (lines_tx, mut lines_rx) = mpsc::unbounded_channel::<Line>();
    let load = Arc::<QueueLoad>::default();
    let flushed = load.clone();

    tasks.spawn(async move {
        while let Some((line, written)) = lines_rx.recv().await {
            let result = write_line(&mut stdin, &line).await;

            flushed.flushed(line.len() + 1);

            if let Some(written) = written
                && written.send(result.is_ok()).is_err()
            {
                tracing::debug!("pi write ack had no listener");
            }

            if let Err(error) = result {
                tracing::warn!(%error, "pi stdin write failed");

                return;
            }
        }
    });

    StdinLink {
        lines: Some(lines_tx),
        load,
    }
}

async fn write_line(stdin: &mut ChildStdin, line: &str) -> std::io::Result<()> {
    stdin.write_all(line.as_bytes()).await?;
    stdin.write_all(b"\n").await?;
    stdin.flush().await
}

#[cfg(test)]
#[path = "pi-stdin-tests.rs"]
mod tests;
