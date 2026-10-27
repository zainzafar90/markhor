use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;

use crate::preview::scan_parse::SocketRow;
use crate::preview::sweep_ports::{holds, listening_of};

pub type Rows = Pin<Box<dyn Future<Output = Option<Vec<SocketRow>>> + Send>>;

pub type Reader = fn(Vec<u32>) -> Rows;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Holds,
    Lost,
    Unreadable,
}

pub fn system_reader(pids: Vec<u32>) -> Rows {
    Box::pin(async move { listening_of(&pids).await })
}

/* who holds the upstream address, read fresh for each new connection */
pub struct ListenerCheck {
    pid: u32,
    read: Reader,
}

impl ListenerCheck {
    pub fn new(pid: u32, read: Reader) -> Self {
        Self { pid, read }
    }

    pub async fn verify(&self, upstream: SocketAddr) -> Verdict {
        match (self.read)(vec![self.pid]).await {
            Some(rows) if holds(&rows, self.pid, upstream) => Verdict::Holds,
            Some(_) => Verdict::Lost,
            None => Verdict::Unreadable,
        }
    }
}
