use std::future::Future;
use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::access::device_capability::Capability;
use crate::access::device_store::{hold_devices, list_devices};
use crate::access::private_file::PrivateLock;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::store::handle::Store;

tokio::task_local! {
    static REQUESTER: String;
}

/* writes in scope need a live hub mark */
pub async fn as_hub_device<F: Future>(device_id: String, work: F) -> F::Output {
    REQUESTER.scope(device_id, work).await
}

/* device changes wait only for this one write */
pub async fn durable_write<T, F>(app: &App, op: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&rusqlite::Transaction<'_>) -> Result<T, OpError> + Send + 'static,
{
    let requester = REQUESTER.try_with(Clone::clone).ok();

    durable_write_in(&app.store, app.data_dir.clone(), requester, op).await
}

/* lock and mark check run in the writer, held past COMMIT */
async fn durable_write_in<T, F>(
    store: &Store,
    data_dir: PathBuf,
    requester: Option<String>,
    op: F,
) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&rusqlite::Transaction<'_>) -> Result<T, OpError> + Send + 'static,
{
    let (value, held) = store
        .write(move |tx| {
            let held = match &requester {
                Some(id) => Some(hold_if_hub(&data_dir, id)?),
                None => None,
            };

            Ok((op(tx)?, held))
        })
        .await?;

    drop(held);

    Ok(value)
}

/* shared lock first, then the live hub mark */
fn hold_if_hub(data_dir: &Path, device_id: &str) -> Result<PrivateLock, OpError> {
    let held = hold_devices(data_dir).map_err(OpError::Persistence)?;
    let devices = list_devices(data_dir).map_err(OpError::Persistence)?;
    let is_hub = devices
        .iter()
        .any(|device| device.device_id == device_id && device.capabilities.has(Capability::Hub));

    match is_hub {
        true => Ok(held),
        false => Err(OpError::rejected(
            ErrorCode::HubOnly,
            "this device is no longer the hub",
        )),
    }
}

#[cfg(test)]
#[path = "transfer-hub-guard-tests.rs"]
mod tests;
