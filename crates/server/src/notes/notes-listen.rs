use markhor_contract::adapter::AdapterNote;
use markhor_contract::harness::Harness;
use tokio::sync::mpsc;

use crate::adapter_select::Adapters;
use crate::attachment::files::AttachmentDir;
use crate::notes::burst_step::apply_burst_step;
use crate::notes::parked_reply::record_parked_reply;
use crate::notes::parked_subagent::record_parked_subagent;
use crate::process::marker::read_start_marker_async;
use crate::process::shared::record_shared;
use crate::store::handle::Store;

const NOTE_BUFFER: usize = 64;

/* after boot cleanup; ends when the adapter drops */
pub fn listen_notes(store: &Store, adapters: &Adapters, dir: &AttachmentDir) {
    for harness in adapters.harnesses() {
        let Some(adapter) = adapters.get(harness) else {
            continue;
        };
        let (notes, receiver) = mpsc::channel(NOTE_BUFFER);

        adapter.attach_notes(notes);
        tokio::spawn(drain_notes(store.clone(), dir.clone(), harness, receiver));
    }
}

async fn drain_notes(
    store: Store,
    dir: AttachmentDir,
    harness: Harness,
    mut notes: mpsc::Receiver<AdapterNote>,
) {
    while let Some(note) = notes.recv().await {
        apply_note(&store, &dir, harness, note).await;
    }
}

async fn apply_note(store: &Store, dir: &AttachmentDir, harness: Harness, note: AdapterNote) {
    let Some(note) = store.parked_masks().mask(note) else {
        return;
    };

    match note {
        AdapterNote::SharedProcess {
            process_group,
            recorded,
        } => {
            let result = record_shared_process(store, harness, process_group).await;

            recorded.settle(result);
        }
        AdapterNote::ParkedReply {
            conversation_id,
            text,
        } => {
            let meta = store.meta();
            let written = store
                .write(move |tx| record_parked_reply(tx, meta, conversation_id, text))
                .await;

            /* never the text: it may hold secrets */
            if let Err(error) = written {
                tracing::error!(%conversation_id, %error, "parked agent reply not recorded");
            }
        }
        AdapterNote::ParkedStep {
            conversation_id,
            burst_id,
            step,
        } => {
            let written = apply_burst_step(store, dir, conversation_id, burst_id, step).await;

            if let Err(error) = written {
                tracing::error!(%conversation_id, %burst_id, %error, "parked agent step not recorded");
            }
        }
        AdapterNote::BackgroundTasks {
            conversation_id,
            tasks,
        } => store
            .background_tasks()
            .set_tasks(conversation_id, harness, tasks),
        AdapterNote::Awake {
            conversation_id,
            awake,
        } => store
            .background_tasks()
            .set_awake(conversation_id, harness, awake),
        AdapterNote::Wakeup {
            conversation_id,
            due_ms,
        } => store
            .background_tasks()
            .set_wakeup(conversation_id, harness, due_ms),
        AdapterNote::ParkedSubagent {
            conversation_id,
            update,
        } => {
            let meta = store.meta();
            let pending = store.parked_pending();
            let written = store
                .write(move |tx| {
                    record_parked_subagent(tx, meta, conversation_id, &update, &pending)
                })
                .await;

            if let Err(error) = written {
                tracing::error!(%conversation_id, %error, "parked sub-agent not recorded");
            }
        }
    }
}

async fn record_shared_process(
    store: &Store,
    harness: Harness,
    process_group: u32,
) -> Result<(), String> {
    let marker = match read_start_marker_async(process_group).await {
        Ok(Some(marker)) => marker,
        Ok(None) => {
            tracing::warn!(
                process_group,
                "shared agent server ended before it was recorded"
            );

            return Err("the server ended before it was recorded".to_owned());
        }
        Err(error) => {
            tracing::error!(process_group, %error, "cannot read shared server start marker");

            return Err("the server's start marker is unreadable".to_owned());
        }
    };
    let recorded = store
        .write(move |tx| record_shared(tx, harness.as_str(), process_group, &marker))
        .await;

    match recorded {
        Ok(()) => {
            tracing::info!(process_group, "recorded shared agent server");

            Ok(())
        }
        Err(error) => {
            tracing::error!(process_group, %error, "shared agent server not recorded");

            Err("the server could not be recorded".to_owned())
        }
    }
}
