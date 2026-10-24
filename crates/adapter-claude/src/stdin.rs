use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::sync::{mpsc, oneshot};

pub struct StdinLink {
    pub lines: Option<mpsc::UnboundedSender<String>>,
    pub written: oneshot::Receiver<bool>,
}

impl StdinLink {
    pub fn send(&self, line: String) {
        let Some(lines) = &self.lines else {
            return;
        };

        if lines.send(line).is_err() {
            tracing::debug!("claude stdin already closed");
        }
    }

    pub fn close(&mut self) {
        self.lines = None;
    }
}

/* stdin stays open until the link closes */
pub fn spawn_writer(mut stdin: ChildStdin, prompt: String) -> StdinLink {
    let (lines_tx, mut lines_rx) = mpsc::unbounded_channel::<String>();
    let (written_tx, written_rx) = oneshot::channel();

    tokio::spawn(async move {
        let first = write_line(&mut stdin, &prompt).await;

        if let Err(error) = &first {
            tracing::warn!(%error, "claude prompt write failed");
        }

        if written_tx.send(first.is_ok()).is_err() || first.is_err() {
            return;
        }

        while let Some(line) = lines_rx.recv().await {
            if let Err(error) = write_line(&mut stdin, &line).await {
                tracing::debug!(%error, "claude stdin write failed");

                return;
            }
        }
    });

    StdinLink {
        lines: Some(lines_tx),
        written: written_rx,
    }
}

async fn write_line(stdin: &mut ChildStdin, line: &str) -> std::io::Result<()> {
    stdin.write_all(line.as_bytes()).await?;
    stdin.write_all(b"\n").await?;
    stdin.flush().await
}
