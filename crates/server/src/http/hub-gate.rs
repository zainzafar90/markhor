use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::http::error::ApiError;
use crate::server_app::App;
use zenro_contract::reply::ErrorCode;

/* only a paired device marked as the hub; read live, never from the sign-in */
pub fn check_hub(app: &App, owner: &DeviceOwner) -> Result<(), ApiError> {
    let env = app.environment_id();
    let Some(id) = owner.id.as_deref() else {
        return Err(ApiError::new(
            Some(env),
            ErrorCode::HubOnly,
            "the host token cannot drive a move; use the hub's device token \
             (zenro device add <name> --hub)",
        ));
    };
    let devices = list_devices(&app.data_dir).map_err(|error| {
        tracing::error!(%error, "cannot read the device list for a hub check");

        ApiError::persistence(env, "cannot check this device right now; retry")
    })?;
    let is_hub = devices
        .iter()
        .any(|device| device.device_id == id && device.capabilities.has(Capability::Hub));

    match is_hub {
        true => Ok(()),
        false => Err(ApiError::new(
            Some(env),
            ErrorCode::HubOnly,
            format!("only the hub may do this; on this machine run: zenro device hub {id} on"),
        )),
    }
}
