use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, header};
use markhor_contract::device::{PairClaim, PairedDevice};
use markhor_contract::reply::ErrorCode;

use crate::access::device_kind::kind_from_user_agent;
use crate::access::device_pairing::claim_pairing;
use crate::access::device_store::now_unix;
use crate::access::rate_limit::Admission;
use crate::http::error::ApiError;
use crate::server_app::App;

/* no bearer here: the one-use code is the credential */
pub async fn post_pair(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Result<Json<PairClaim>, JsonRejection>,
) -> Result<Json<PairedDevice>, ApiError> {
    let env = app.environment_id();

    if let Admission::Limited { retry_after_secs } = app.pair_limiter.check() {
        return Err(ApiError::rate_limited(
            env,
            "too many pairings",
            retry_after_secs,
        ));
    }

    let Json(claim) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let kind = headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .and_then(kind_from_user_agent);
    let claimed = now_unix().and_then(|now| claim_pairing(&app.data_dir, &claim.code, now, kind));

    match claimed {
        Ok(Some(minted)) => {
            tracing::info!(device_id = %minted.device_id, "device paired");

            Ok(Json(PairedDevice {
                environment_id: env,
                device_id: minted.device_id,
                token: minted.token,
            }))
        }
        Ok(None) => {
            tracing::warn!("pairing refused: unknown, used or expired code");

            Err(ApiError::new(
                Some(env),
                ErrorCode::Unauthorized,
                "this pairing link was used or has expired; run markhor pair again",
            ))
        }
        Err(error) => {
            tracing::error!(%error, "pairing failed");

            Err(ApiError::persistence(
                env,
                "pairing was not stored; try the link again",
            ))
        }
    }
}
