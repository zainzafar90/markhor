use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::server_app::App;

pub fn require_owner(app: &App, asker: &DeviceOwner) -> Result<(), ApiError> {
    if !asker.is_owner {
        return Err(ApiError::new(
            Some(app.environment_id()),
            ErrorCode::OwnerOnly,
            "only an owner device may read worktree settings or change worktree ownership",
        ));
    }

    Ok(())
}
