use crate::preview::registry_types::Entry;

pub(super) async fn retire(cell: &mut Option<Entry>) {
    let Some(entry) = cell.as_mut() else {
        return;
    };

    entry.shared.close();
    entry.shared.mark_stopped();

    entry.shared.access.clear();

    entry.serve.abort();

    if let Err(error) = (&mut entry.serve).await
        && !error.is_cancelled()
    {
        tracing::warn!(%error, "preview listener task failed");
    }

    tracing::info!(slot = entry.shared.index, "preview slot closed");

    cell.take();
}
