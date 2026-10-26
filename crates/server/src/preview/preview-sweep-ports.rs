use crate::preview::scan_parse::SocketRow;
use crate::preview::scan_table::read_listening;
use crate::preview::slot::SlotShared;

/* None when unreadable: nobody is cut on a failed read */
pub(super) async fn listening_of(pids: &[u32]) -> Option<Vec<SocketRow>> {
    if pids.is_empty() {
        return None;
    }

    match read_listening(pids).await {
        Ok(rows) => Some(rows),
        Err(error) => {
            tracing::warn!(%error, "cannot read listeners; preview ports not rechecked");
            None
        }
    }
}

/* the approved process, not a newcomer, still listens on the upstream address */
pub(super) fn holds(rows: &[SocketRow], pid: u32, shared: &SlotShared) -> bool {
    rows.iter().any(|row| {
        row.pid == pid
            && row.port == shared.upstream.port()
            && row.hosts.contains(&shared.upstream.ip())
    })
}
