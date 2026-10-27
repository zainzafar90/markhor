use std::sync::Arc;
use std::time::Duration;

use crate::server_app::App;
use crate::transfer::hub::spawn_drive;
use crate::transfer::hub_store::open_transfers;

/* any unsettled move is asked again this often; a live driver is skipped */
const ASK_AGAIN: Duration = Duration::from_secs(30);

async fn ask_all(app: &Arc<App>) {
    let open = match app.store.read(|conn| open_transfers(conn)).await {
        Ok(open) => open,
        Err(error) => {
            tracing::error!(%error, "cannot list moves that did not settle");

            return;
        }
    };

    for transfer in open {
        spawn_drive(app, transfer.transfer_id);
    }
}

/* after a restart every unsettled move picks up where its target says it is */
pub async fn keep_resolving(app: Arc<App>) {
    let mut shutdown = app.shutdown.clone();

    ask_all(&app).await;

    loop {
        tokio::select! {
            _ = tokio::time::sleep(ASK_AGAIN) => ask_all(&app).await,
            _ = shutdown.changed() => return,
        }
    }
}
