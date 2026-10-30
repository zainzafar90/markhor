use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::{Extension, Json};
use markhor_contract::device::{NewPairingLink, PairingLink};

use crate::access::auth::DeviceOwner;
use crate::access::device_pairing::{PAIRING_TTL_SECS, start_pairing_as};
use crate::access::device_store::now_unix;
use crate::access::device_token::device_name;
use crate::access::rate_limit::Admission;
use crate::http::device_guard::{admit_owner, owner_only};
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::server_app::App;

/* the device that claims it is never an owner */
pub async fn post_pairing_link(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
    body: Result<Json<NewPairingLink>, JsonRejection>,
) -> Result<Json<PairingLink>, ApiError> {
    admit_owner(&app, &asker, "pairing link")?;

    let env = app.environment_id();
    let body = json_body(env, body)?;

    device_name(&body.name).map_err(|message| ApiError::invalid(env, message))?;

    if let Admission::Limited { retry_after_secs } = app.link_limiter.check() {
        tracing::warn!(
            by = asker.label(),
            retry_after_secs,
            "pairing links limited"
        );

        return Err(ApiError::rate_limited(
            env,
            "too many pairing links; wait a little",
            retry_after_secs,
        ));
    }

    let made = now_unix().and_then(|now| {
        start_pairing_as(&app.data_dir, asker.id.as_deref(), &body.name, now)
            .map(|code| (code, now))
    });
    let (code, now) = made.map_err(|error| {
        tracing::error!(%error, "pairing link not stored");

        ApiError::persistence(env, "the link was not stored; try again")
    })?;
    let Some(code) = code else {
        return Err(owner_only(&app, &asker, "pairing link"));
    };

    tracing::info!(by = asker.label(), name = %body.name.trim(), "pairing link made");

    Ok(Json(PairingLink {
        environment_id: env,
        code,
        expires_at_unix: now + PAIRING_TTL_SECS,
        ttl_secs: PAIRING_TTL_SECS,
    }))
}
