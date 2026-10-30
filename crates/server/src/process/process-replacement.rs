use std::sync::{Arc, OnceLock};

use markhor_adapter_claude::ProcessOwner;
use markhor_contract::ids::RunId;
use tokio::sync::oneshot;

use crate::process::own::{ProcessIdentity, owned_process};
use crate::process::record::replace_process;
use crate::store::handle::Store;

pub fn replacement_owner(store: Arc<OnceLock<Store>>) -> ProcessOwner {
    Arc::new(move |run_id, group| {
        let store = store.get().cloned();
        let (sender, receiver) = oneshot::channel();

        tokio::spawn(async move {
            let result = remember_replacement(store, run_id, group).await;

            let _ = sender.send(result);
        });

        receiver
    })
}

async fn remember_replacement(
    store: Option<Store>,
    run_id: RunId,
    group: u32,
) -> Result<(), String> {
    let store = store.ok_or("replacement ownership store is unavailable")?;
    let identity = tokio::task::spawn_blocking(move || owned_process(run_id, Some(group)))
        .await
        .map_err(|error| format!("replacement identity failed: {error}"))?;
    let ProcessIdentity::Known(owned) = identity else {
        return Err("replacement process identity is unknown".into());
    };

    commit_replacement(store, owned).await
}

async fn commit_replacement(
    store: Store,
    owned: crate::process::record::OwnedProcess,
) -> Result<(), String> {
    match store.write(move |tx| replace_process(tx, &owned)).await {
        Ok(true) => Ok(()),
        Ok(false) => Err("replacement's run is no longer active".into()),
        Err(error) => Err(format!("replacement ownership was not committed: {error}")),
    }
}

#[cfg(test)]
#[path = "process-replacement-tests.rs"]
mod tests;
