use std::future::Future;
use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::access::device_capability::Capability;
use crate::access::device_store::{hold_devices, list_devices};
use crate::access::private_file::PrivateLock;
use crate::op_error::OpError;
use crate::server_app::App;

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
    let held = match REQUESTER.try_with(Clone::clone) {
        Ok(id) => Some(hold_hub(app.data_dir.clone(), id).await?),
        Err(_) => None,
    };
    let done = app.store.write(op).await;

    drop(held);

    done
}

async fn hold_hub(data_dir: PathBuf, device_id: String) -> Result<PrivateLock, OpError> {
    tokio::task::spawn_blocking(move || hold_if_hub(&data_dir, &device_id))
        .await
        .map_err(|error| OpError::Persistence(format!("device lock task failed: {error}")))?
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
