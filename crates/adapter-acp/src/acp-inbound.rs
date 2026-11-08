use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::ChildStdout;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc};

use crate::acp_sign_in_link::{SignInLink, link_in_stdout_line};
use crate::acp_wire::{Incoming, parse_line};

/* sign-in only: gets links found among stray lines */
pub type LinkSink = Box<dyn FnMut(SignInLink) + Send>;

/* cap one frame; memory guard */
pub const MAX_LINE: usize = 16 * 1024 * 1024;
const BUFFER_KIB: usize = 32 * 1024;

pub enum Inbound {
    /* dropping the permit returns bytes to the budget */
    Msg(Incoming, OwnedSemaphorePermit),
    Bad,
    Failed(String),
}

/* waiting frames hold at most BUFFER_KIB of output */
pub fn buffer_budget() -> Arc<Semaphore> {
    Arc::new(Semaphore::new(BUFFER_KIB))
}

pub async fn read_loop(
    stdout: ChildStdout,
    inbound: mpsc::Sender<Inbound>,
    budget: Arc<Semaphore>,
    mut on_link: Option<LinkSink>,
) {
    let mut reader = BufReader::new(stdout);
    let mut line = Vec::new();

    loop {
        line.clear();

        let read = {
            let mut limited = (&mut reader).take(MAX_LINE as u64 + 1);

            limited.read_until(b'\n', &mut line).await
        };
        let frame = match read {
            Ok(0) => return,
            Ok(_) if line.len() > MAX_LINE => Inbound::Failed("an agent line was too long".into()),
            Ok(_) => frame_of(&line, &budget, on_link.as_mut()).await,
            Err(error) => Inbound::Failed(format!("cannot read the agent: {error}")),
        };
        let stop = matches!(frame, Inbound::Failed(_));

        if inbound.send(frame).await.is_err() || stop {
            return;
        }
    }
}

async fn frame_of(line: &[u8], budget: &Arc<Semaphore>, on_link: Option<&mut LinkSink>) -> Inbound {
    let Ok(text) = std::str::from_utf8(line) else {
        tracing::debug!(bytes = line.len(), "agent line is not UTF-8");

        return Inbound::Bad;
    };

    match parse_line(text.trim()) {
        Ok(message) => hold(message, line.len(), budget).await,
        Err(error) => {
            tracing::debug!(%error, bytes = line.len(), "agent line is not JSON-RPC");

            if let (Some(on_link), Some(link)) = (on_link, link_in_stdout_line(text)) {
                on_link(link);
            }

            Inbound::Bad
        }
    }
}

async fn hold(message: Incoming, bytes: usize, budget: &Arc<Semaphore>) -> Inbound {
    let kib = u32::try_from(bytes.div_ceil(1024).min(BUFFER_KIB)).unwrap_or(u32::MAX);

    match budget.clone().acquire_many_owned(kib).await {
        Ok(permit) => Inbound::Msg(message, permit),
        Err(_) => Inbound::Failed("the agent buffer closed".into()),
    }
}
