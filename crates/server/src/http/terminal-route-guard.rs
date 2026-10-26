use zenro_contract::reply::ErrorCode;
use zenro_contract::terminal::TerminalPermission;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::terminal::access::{permission, refusal};

pub fn who(owner: &DeviceOwner) -> String {
    owner.0.clone().unwrap_or_else(|| "host".to_owned())
}

pub fn current(app: &App, owner: &DeviceOwner) -> Result<TerminalPermission, ApiError> {
    permission(
        &app.data_dir,
        app.terminals.config().public_bind,
        owner.0.as_deref(),
    )
    .map_err(|error| {
        tracing::error!(%error, "cannot read the device list for a terminal check");

        ApiError::new(
            Some(app.environment_id()),
            ErrorCode::PersistenceFailed,
            "cannot check this device right now; retry",
        )
    })
}

/* every terminal route but access starts here */
pub fn require(app: &App, owner: &DeviceOwner, what: &str) -> Result<(), ApiError> {
    let allowed = current(app, owner)?;

    if allowed == TerminalPermission::Allowed {
        return Ok(());
    }

    tracing::warn!(device = %who(owner), what, ?allowed, "terminal refused");

    Err(ApiError::new(
        Some(app.environment_id()),
        ErrorCode::TerminalOff,
        refusal(allowed),
    ))
}
