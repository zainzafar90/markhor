use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;

use crate::preview::peer::peer_held;
use crate::preview::scan_parse::SocketRow;
use crate::preview::sweep_ports::{holds, listening_of, still_running};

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

/* holder of upstream address, read fresh per connection */
pub struct ListenerCheck {
    pid: u32,
    /* a reused pid is not the approved process */
    started: String,
    read: Reader,
}

impl ListenerCheck {
    pub fn new(pid: u32, started: String, read: Reader) -> Self {
        Self { pid, started, read }
    }

    /* ours: our end of the connection */
    pub async fn verify(&self, upstream: SocketAddr, ours: SocketAddr) -> Verdict {
        if !still_running(self.pid, &self.started).await {
            return Verdict::Lost;
        }

        match (self.read)(vec![self.pid]).await {
            Some(rows) if holds(&rows, self.pid, upstream) => {}
            Some(_) => return Verdict::Lost,
            None => return Verdict::Unreadable,
        }

        /* listener may change hands after connecting */
        match peer_held(self.pid, ours, upstream).await {
            Some(true) => Verdict::Holds,
            Some(false) => Verdict::Lost,
            None => Verdict::Unreadable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::marker::read_start_marker;

    #[tokio::test]
    async fn a_listener_of_a_reused_pid_is_not_the_approved_process() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let upstream = listener.local_addr().unwrap();
        let client = std::net::TcpStream::connect(upstream).unwrap();
        let ours = client.local_addr().unwrap();
        let (_accepted, _) = listener.accept().unwrap();
        let pid = std::process::id();
        let started = read_start_marker(pid).unwrap().unwrap();
        let approved = ListenerCheck::new(pid, started, system_reader);
        let reused = ListenerCheck::new(pid, "another start".to_owned(), system_reader);

        assert_eq!(approved.verify(upstream, ours).await, Verdict::Holds);
        assert_eq!(reused.verify(upstream, ours).await, Verdict::Lost);
    }
}
