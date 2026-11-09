use markhor_contract::ids::RunId;

use crate::process::marker::read_start_marker;
use crate::process::record::{OwnedProcess, current_process, record_process};
use crate::store::handle::Store;
use crate::warm::store::{WarmProcess, forget_warm};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessIdentity {
    /* the adapter runs no process */
    NoProcess,
    Known(OwnedProcess),
    /* running, but its start marker is unreadable */
    Unknown,
}

/* read in start_turn's thread, right after it returns */
pub fn owned_process(run_id: RunId, process_group: Option<u32>) -> ProcessIdentity {
    let Some(process_group) = process_group else {
        return ProcessIdentity::NoProcess;
    };

    match read_start_marker(process_group) {
        Ok(Some(start_marker)) => ProcessIdentity::Known(OwnedProcess {
            run_id,
            process_group,
            start_marker,
        }),
        Ok(None) => {
            tracing::warn!(%run_id, process_group, "agent group exited before it was recorded");

            ProcessIdentity::Unknown
        }
        Err(error) => {
            tracing::error!(%run_id, process_group, %error, "cannot read agent start marker");

            ProcessIdentity::Unknown
        }
    }
}

/* reused agent's warm row moves in one write */
pub async fn remember_process(
    store: &Store,
    identity: &ProcessIdentity,
    reused: Option<WarmProcess>,
) {
    let ProcessIdentity::Known(owned) = identity.clone() else {
        return;
    };
    let run_id = owned.run_id;
    let process_group = owned.process_group;
    let moved = store
        .write(move |tx| {
            /* the adapter may have recorded it before its prompt */
            let recorded = record_process(tx, &owned)?
                || current_process(tx, owned.run_id)?.as_ref() == Some(&owned);

            if let (true, Some(parked)) = (recorded, &reused) {
                forget_warm(tx, parked)?;
            }

            Ok(recorded)
        })
        .await;

    match moved {
        Ok(true) => tracing::info!(%run_id, process_group, "recorded agent process group"),
        Ok(false) => tracing::warn!(%run_id, "run ended before its process group was recorded"),
        Err(error) => tracing::error!(
            %run_id,
            process_group,
            %error,
            "agent group not recorded; any warm row still owns it"
        ),
    }
}

pub async fn current_identity(
    store: &Store,
    run_id: RunId,
    original: ProcessIdentity,
) -> ProcessIdentity {
    match store.read(move |conn| current_process(conn, run_id)).await {
        Ok(Some(owned)) => ProcessIdentity::Known(owned),
        Ok(None) => original,
        Err(error) => {
            tracing::error!(%run_id, %error, "cannot read current process ownership");

            ProcessIdentity::Unknown
        }
    }
}
