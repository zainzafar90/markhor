use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use zenro_contract::device::{PairClaim, PairedDevice};
use zenro_contract::reply::ErrorCode;

use crate::access::device_store::{claim_pairing, now_unix};
use crate::access::rate_limit::Admission;
use crate::http::error::ApiError;
use crate::server_app::App;

/* no bearer here: the one-use code is the credential */
pub async fn post_pair(
    State(app): State<Arc<App>>,
    body: Result<Json<PairClaim>, JsonRejection>,
) -> Result<Json<PairedDevice>, ApiError> {
    let env = app.environment_id();

    if let Admission::Limited { retry_after_secs } = app.pair_limiter.check() {
        let mut error = ApiError::new(Some(env), ErrorCode::RateLimited, "too many pairings");
        error.retry_after_secs = Some(retry_after_secs);

        return Err(error);
    }

    let Json(claim) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let claimed = now_unix().and_then(|now| claim_pairing(&app.data_dir, &claim.code, now));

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
                "this pairing link was used or has expired; run zenro pair again",
            ))
        }
        Err(error) => {
            tracing::error!(%error, "pairing failed");

            Err(ApiError::new(
                Some(env),
                ErrorCode::PersistenceFailed,
                "pairing was not stored; try the link again",
            ))
        }
    }
}
