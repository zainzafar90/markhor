use std::time::Duration;

use tokio::io::AsyncRead;
use tokio::task::JoinHandle;

use crate::stderr_tail::{StderrTail, drain_stderr};

/* a detached tool may hold stderr open, so the reader dies with its owner */
pub struct StderrDrain(JoinHandle<()>);

impl StderrDrain {
    pub fn start<R>(stderr: R, tail: StderrTail, agent: &'static str) -> Self
    where
        R: AsyncRead + Unpin + Send + 'static,
    {
        Self(tokio::spawn(drain_stderr(stderr, tail, agent)))
    }

    pub fn own(task: JoinHandle<()>) -> Self {
        Self(task)
    }

    /* what arrived by the end of the grace is kept */
    pub async fn settle(&mut self, grace: Duration) {
        if tokio::time::timeout(grace, &mut self.0).await.is_err() {
            tracing::debug!("agent stderr still open after its exit");
        }
    }
}

impl Drop for StderrDrain {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncWriteExt, duplex};

    use super::*;

    #[tokio::test]
    async fn dropping_the_drain_stops_a_reader_whose_pipe_never_closes() {
        let (mut writer, reader) = duplex(64);
        let drain = StderrDrain::start(reader, StderrTail::default(), "test");

        writer.write_all(b"warming up\n").await.unwrap();
        drop(drain);

        let closed = tokio::time::timeout(Duration::from_secs(2), async {
            while writer.write_all(b"x").await.is_ok() {
                tokio::task::yield_now().await;
            }
        })
        .await;

        assert!(closed.is_ok(), "the reader task kept the pipe open");
    }

    #[tokio::test]
    async fn settling_waits_no_longer_than_the_grace() {
        let (_writer, reader) = duplex(64);
        let mut drain = StderrDrain::start(reader, StderrTail::default(), "test");
        let begun = tokio::time::Instant::now();

        drain.settle(Duration::from_millis(50)).await;

        assert!(begun.elapsed() < Duration::from_secs(1));
    }
}
