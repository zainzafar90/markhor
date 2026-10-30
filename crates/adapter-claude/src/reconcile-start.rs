use std::path::Path;

use markhor_contract::adapter::AdapterError;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use tokio::sync::oneshot;

use crate::transcript::reconcile_session;

/* read-only; an account's history lives in its own folder */
pub fn start_reconcile(
    default_root: Option<&Path>,
    request: ReconcileRequest,
) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
    if uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
        return Err(AdapterError::InvalidRequest(
            "native session id must be a UUID".to_owned(),
        ));
    }

    let runtime = tokio::runtime::Handle::try_current()
        .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;
    let config_root = request
        .config_dir
        .clone()
        .or_else(|| default_root.map(Path::to_path_buf));
    let (sender, receiver) = oneshot::channel();

    runtime.spawn_blocking(move || {
        let verdict = reconcile_session(config_root.as_deref(), &request);

        if sender.send(verdict).is_err() {
            tracing::debug!("reconcile answered after its receiver closed");
        }
    });

    Ok(receiver)
}
