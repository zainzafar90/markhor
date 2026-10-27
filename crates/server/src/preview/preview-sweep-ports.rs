use std::net::SocketAddr;
use std::time::Duration;

use crate::preview::scan_parse::SocketRow;
use crate::preview::scan_table::read_listening;
use crate::process::marker::read_start_marker;

const SCAN_LIMIT: Duration = Duration::from_secs(2);

/* None: ownership could not be read, so callers refuse to forward */
pub(super) async fn listening_of(pids: &[u32]) -> Option<Vec<SocketRow>> {
    match tokio::time::timeout(SCAN_LIMIT, read_listening(pids)).await {
        Ok(Ok(rows)) => Some(rows),
        Ok(Err(error)) => {
            tracing::warn!(%error, "cannot read listeners; previews are not forwarded");
            None
        }
        Err(_) => {
            tracing::warn!("the listener read was slow; previews are not forwarded");
            None
        }
    }
}

/* every socket that can answer the upstream address belongs to the approved process */
pub(super) fn holds(rows: &[SocketRow], pid: u32, upstream: SocketAddr) -> bool {
    let mut covering = rows
        .iter()
        .filter(|row| row.port == upstream.port() && row.hosts.contains(&upstream.ip()))
        .peekable();

    covering.peek().is_some() && covering.all(|row| row.pid == pid)
}

/* a reused pid is not the same process */
pub(super) async fn still_running(pid: u32, started: &str) -> bool {
    let read = tokio::task::spawn_blocking(move || read_start_marker(pid)).await;

    match read {
        Ok(Ok(Some(marker))) => marker == started,
        Ok(Ok(None)) => false,
        Ok(Err(error)) => {
            tracing::warn!(%error, "cannot check the preview process; treating it as ended");
            false
        }
        Err(error) => {
            tracing::warn!(%error, "the process check stopped; treating it as ended");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    use super::*;

    const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const V6: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);

    fn row(pid: u32, hosts: &[IpAddr]) -> SocketRow {
        SocketRow {
            pid,
            port: 5173,
            hosts: hosts.to_vec(),
        }
    }

    fn at(ip: IpAddr) -> SocketAddr {
        SocketAddr::new(ip, 5173)
    }

    #[test]
    fn the_approved_process_alone_on_the_address_holds_it() {
        assert!(holds(&[row(7, &[V6])], 7, at(V6)));
        assert!(holds(&[row(7, &[V4, V6])], 7, at(V4)));
    }

    #[test]
    fn no_listener_or_another_family_is_not_holding() {
        assert!(!holds(&[], 7, at(V6)));
        assert!(!holds(&[row(7, &[V4])], 7, at(V6)));
    }

    #[test]
    fn a_newcomer_on_the_same_address_breaks_ownership_even_if_the_old_process_listens_elsewhere() {
        /* the old process moved to a v4 wildcard; another took ::1 */
        let rows = [row(7, &[V4]), row(99, &[V6])];

        assert!(!holds(&rows, 7, at(V6)));
        assert!(holds(&rows, 7, at(V4)));
    }

    #[test]
    fn an_unknown_process_on_the_address_counts_as_a_newcomer() {
        assert!(!holds(&[row(7, &[V4]), row(0, &[V4])], 7, at(V4)));
    }
}
