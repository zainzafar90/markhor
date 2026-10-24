use zenro_contract::ids::RunId;

use crate::process::marker::read_start_marker;
use crate::process::record::{OwnedProcess, record_process};
use crate::store::handle::Store;

/* read in start_turn's thread, right after it returns */
pub fn owned_process(run_id: RunId, process_group: Option<u32>) -> Option<OwnedProcess> {
    let process_group = process_group?;

    match read_start_marker(process_group) {
        Ok(Some(start_marker)) => Some(OwnedProcess {
            run_id,
            process_group,
            start_marker,
        }),
        Ok(None) => {
            tracing::warn!(%run_id, process_group, "agent group exited before it was recorded");

            None
        }
        Err(error) => {
            tracing::error!(%run_id, process_group, %error, "cannot read agent start marker");

            None
        }
    }
}

/* a failure here only loses crash cleanup */
pub async fn remember_process(store: &Store, owned: Option<OwnedProcess>) {
    let Some(owned) = owned else {
        return;
    };

    let run_id = owned.run_id;
    let process_group = owned.process_group;

    match store.write(move |tx| record_process(tx, &owned)).await {
        Ok(true) => tracing::info!(%run_id, process_group, "recorded agent process group"),
        Ok(false) => tracing::warn!(%run_id, "run ended before its process group was recorded"),
        Err(error) => tracing::error!(
            %run_id,
            process_group,
            %error,
            "agent group not recorded; a crash would leave it running"
        ),
    }
}
