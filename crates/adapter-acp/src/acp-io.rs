use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::{ChildStdin, ChildStdout};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinSet;

use crate::acp_inbound::{Inbound, buffer_budget, read_loop};
use crate::acp_watch::Watch;
use crate::acp_wire::{Incoming, notification_line, request_line, result_line};

const MAX_BAD_LINES: u32 = 200;
const INBOUND_BUFFER: usize = 256;

#[derive(Debug, PartialEq)]
pub enum Recv {
    Msg(Incoming),
    Closed(Option<String>),
}

type Outgoing = (String, Option<oneshot::Sender<bool>>);

pub struct Conn {
    out: mpsc::UnboundedSender<Outgoing>,
    input: mpsc::Receiver<Inbound>,
    next_id: u64,
    bad_lines: u32,
    pub watch: Watch,
    _tasks: JoinSet<()>,
}

impl Conn {
    pub fn attach(stdin: ChildStdin, stdout: ChildStdout) -> Self {
        let (out, lines) = mpsc::unbounded_channel();
        let (inbound, input) = mpsc::channel(INBOUND_BUFFER);
        let mut tasks = JoinSet::new();

        tasks.spawn(write_loop(stdin, lines, inbound.downgrade()));
        tasks.spawn(read_loop(stdout, inbound, buffer_budget()));

        Self {
            out,
            input,
            next_id: 1,
            bad_lines: 0,
            watch: Watch::default(),
            _tasks: tasks,
        }
    }

    /* what already arrived: a mode update must not wait for the prompt */
    pub fn drain_notes(&mut self) {
        while let Ok(Inbound::Msg(message, _held)) = self.input.try_recv() {
            self.watch.read_ahead(message);
        }
    }

    pub fn request(&mut self, method: &str, params: &Value) -> u64 {
        self.send_request(method, params, None)
    }

    pub fn request_tracked(
        &mut self,
        method: &str,
        params: &Value,
    ) -> (u64, oneshot::Receiver<bool>) {
        let (written, flushed) = oneshot::channel();

        (self.send_request(method, params, Some(written)), flushed)
    }

    fn send_request(
        &mut self,
        method: &str,
        params: &Value,
        written: Option<oneshot::Sender<bool>>,
    ) -> u64 {
        let id = self.next_id;

        self.next_id += 1;
        self.push(request_line(id, method, params), written);

        id
    }

    pub fn notify(&self, method: &str, params: &Value) {
        self.push(notification_line(method, params), None);
    }

    pub fn reply(&self, id: &Value, result: &Value) {
        self.push(result_line(id, result), None);
    }

    pub fn reply_error(&self, id: &Value, code: i64, message: &str) {
        self.push(crate::acp_wire::error_line(id, code, message), None);
    }

    pub async fn recv(&mut self) -> Recv {
        if let Some(message) = self.watch.next_ahead() {
            return Recv::Msg(message);
        }

        loop {
            match self.input.recv().await {
                Some(Inbound::Msg(message, _held)) => return Recv::Msg(message),
                Some(Inbound::Bad) => {
                    self.bad_lines += 1;

                    if self.bad_lines > MAX_BAD_LINES {
                        return Recv::Closed(Some(
                            "the agent writes output that is not JSON-RPC".to_owned(),
                        ));
                    }
                }
                Some(Inbound::Failed(reason)) => return Recv::Closed(Some(reason)),
                None => return Recv::Closed(None),
            }
        }
    }

    fn push(&self, line: String, written: Option<oneshot::Sender<bool>>) {
        if self.out.send((line, written)).is_err() {
            tracing::debug!("agent stdin already closed");
        }
    }
}

async fn write_loop(
    mut stdin: ChildStdin,
    mut lines: mpsc::UnboundedReceiver<Outgoing>,
    inbound: mpsc::WeakSender<Inbound>,
) {
    while let Some((line, written)) = lines.recv().await {
        let result = write_line(&mut stdin, &line).await;

        if let Some(written) = written
            && written.send(result.is_ok()).is_err()
        {
            tracing::debug!("agent write ack had no listener");
        }

        if let Err(error) = result {
            tracing::warn!(%error, "agent stdin write failed");

            /* the turn would wait on an agent it cannot reach */
            let failed = Inbound::Failed(format!("cannot write to the agent: {error}"));

            /* weak: a live writer must not keep the channel open after EOF */
            match inbound.upgrade() {
                Some(sender) if sender.send(failed).await.is_ok() => {}
                _ => tracing::debug!("agent write failure had no listener"),
            }

            return;
        }
    }
}

async fn write_line(stdin: &mut ChildStdin, line: &str) -> std::io::Result<()> {
    stdin.write_all(line.as_bytes()).await?;
    stdin.write_all(b"\n").await?;
    stdin.flush().await
}
