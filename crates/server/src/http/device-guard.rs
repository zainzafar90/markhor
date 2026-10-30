use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::access::device_admin::Outcome;
use crate::access::rate_limit::Admission;
use crate::http::error::ApiError;
use crate::server_app::App;

pub fn owner_only(app: &App, asker: &DeviceOwner, what: &str) -> ApiError {
    tracing::warn!(
        by = asker.label(),
        what,
        "device change refused: not an owner"
    );

    ApiError::new(
        Some(app.environment_id()),
        ErrorCode::OwnerOnly,
        "only an owner device may change devices",
    )
}

/* owner first, so a guest never spends the owner's bucket; the write checks again */
pub fn admit_owner(app: &App, asker: &DeviceOwner, what: &str) -> Result<(), ApiError> {
    if !asker.is_owner {
        return Err(owner_only(app, asker, what));
    }

    match app.device_limiter.check(asker.label()) {
        Admission::Allowed => Ok(()),
        Admission::Limited { retry_after_secs } => {
            tracing::warn!(
                by = asker.label(),
                what,
                retry_after_secs,
                "device changes limited"
            );

            Err(ApiError::rate_limited(
                app.environment_id(),
                "too many device changes; wait a little",
                retry_after_secs,
            ))
        }
    }
}

/* Ok: the change is saved */
pub fn outcome_ok(
    app: &App,
    asker: &DeviceOwner,
    what: &str,
    outcome: Outcome,
) -> Result<(), ApiError> {
    let env = app.environment_id();

    match outcome {
        Outcome::Done => Ok(()),
        Outcome::NotOwner => Err(owner_only(app, asker, what)),
        Outcome::NotFound => Err(ApiError::new(
            Some(env),
            ErrorCode::NotFound,
            "no such device",
        )),
        Outcome::LastOwner => {
            tracing::warn!(by = asker.label(), what, "refused: last owner");

            Err(ApiError::new(
                Some(env),
                ErrorCode::LastOwner,
                "this is the last owner device; make another device an owner first",
            ))
        }
        Outcome::CleanupFailed => Err(ApiError::persistence(
            env,
            "device revoked, but its phone notifications were not removed; revoke it again to retry",
        )),
    }
}
