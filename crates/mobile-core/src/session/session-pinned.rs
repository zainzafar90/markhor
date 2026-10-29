use std::future::Future;
use std::ops::Deref;
use std::sync::Arc;

use tokio::sync::watch;

use crate::stream::stream_record::Journal;
use crate::wire::wire_transport::Transport;

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub journal: Journal,
    pub seq: u64,
}

pub struct Pinned {
    pub transport: Arc<Transport>,
    pub epoch: u64,
}

impl Deref for Pinned {
    type Target = Transport;

    fn deref(&self) -> &Transport {
        &self.transport
    }
}

pub struct AllowTicket {
    pub pinned: Pinned,
    pub link: u64,
    pub issued_on: u64,
    pub cancelled: watch::Receiver<u64>,
}

pub async fn unless_cancelled<T>(
    issued_on: u64,
    cancelled: &mut watch::Receiver<u64>,
    send: impl Future<Output = T>,
) -> Option<T> {
    tokio::select! {
        biased;
        _ = cancelled.wait_for(|link| *link != issued_on) => None,
        sent = send => Some(sent),
    }
}
