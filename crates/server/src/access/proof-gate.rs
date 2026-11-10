use axum::extract::{OriginalUri, Request};
use axum::http::Uri;
use axum::response::{IntoResponse, Response};
use markhor_contract::reply::ErrorCode;

use crate::access::device_store::now_unix;
use crate::access::proof_replay::Admission;
use crate::access::proof_verify::{
    PROOF_HEADER, ProofRefusal, ProofTarget, Proven, PublicKey, verify_proof,
};
use crate::http::error::ApiError;
use crate::server_app::App;

const FULL_RETRY_SECS: u64 = 5;

#[derive(Debug)]
pub enum Gate {
    Pass,
    Ignore(ProofRefusal),
    Bind(Proven),
    Accept(Proven),
    Refuse(ProofRefusal),
}

/* a bound device never falls back to bearer */
pub fn decide(bound: Option<&PublicKey>, proof: Option<Result<Proven, ProofRefusal>>) -> Gate {
    match (bound, proof) {
        (None, None) => Gate::Pass,
        (None, Some(Err(refusal))) => Gate::Ignore(refusal),
        (None, Some(Ok(proven))) => Gate::Bind(proven),
        (Some(_), None) => Gate::Refuse(ProofRefusal::Missing),
        (Some(_), Some(Err(refusal))) => Gate::Refuse(refusal),
        (Some(key), Some(Ok(proven))) if proven.key != *key => Gate::Refuse(ProofRefusal::WrongKey),
        (Some(_), Some(Ok(proven))) => Gate::Accept(proven),
    }
}

/* path and query exactly as the client sent */
pub fn proof_path(uri: &Uri) -> String {
    match uri.query() {
        Some(query) if !query.is_empty() => format!("{}?{query}", uri.path()),
        _ => uri.path().to_owned(),
    }
}

/* sync: the request must not cross an await */
pub fn read_gate(
    app: &App,
    request: &Request,
    token: &str,
    device_id: &str,
) -> Result<(Gate, u64), String> {
    let now = now_unix()?;
    let uri = request
        .extensions()
        .get::<OriginalUri>()
        .map_or_else(|| request.uri(), |original| &original.0);
    let path = proof_path(uri);
    let target = ProofTarget {
        method: request.method().as_str(),
        path: &path,
        token,
        now_unix: now,
    };
    let proof = presented_proof(request).map(|text| text.and_then(|t| verify_proof(t, &target)));

    Ok((decide(app.proofs.key_of(device_id).as_ref(), proof), now))
}

/* Some: the refusal to send instead */
pub async fn apply_gate(
    app: &App,
    device_id: &str,
    checked: Result<(Gate, u64), String>,
) -> Option<Response> {
    let (gate, now) = match checked {
        Ok(checked) => checked,
        Err(error) => {
            tracing::error!(%error, "cannot read the clock to check a proof");
            return Some(unavailable(app));
        }
    };

    match gate {
        Gate::Pass => None,
        Gate::Ignore(refusal) => {
            tracing::warn!(
                device = device_id,
                ?refusal,
                "unbound device sent a bad proof"
            );
            None
        }
        Gate::Refuse(refusal) => Some(refuse(device_id, refusal)),
        Gate::Accept(proven) => admit(app, device_id, &proven, now),
        Gate::Bind(proven) => bind(app, device_id, proven, now).await,
    }
}

fn presented_proof(request: &Request) -> Option<Result<&str, ProofRefusal>> {
    let mut values = request.headers().get_all(PROOF_HEADER).iter();
    let first = values.next()?;

    if values.next().is_some() {
        return Some(Err(ProofRefusal::Malformed));
    }

    Some(first.to_str().map_err(|_| ProofRefusal::Malformed))
}

fn admit(app: &App, device_id: &str, proven: &Proven, now: u64) -> Option<Response> {
    match app
        .proofs
        .recent
        .admit(device_id, &proven.jti, proven.iat, now)
    {
        Admission::Fresh => None,
        Admission::Replayed => Some(refuse(device_id, ProofRefusal::Replayed)),
        Admission::Full => {
            tracing::warn!(device = device_id, "too many recent proofs to check replay");

            Some(
                ApiError::rate_limited(
                    app.environment_id(),
                    "too many requests; nothing was stored",
                    FULL_RETRY_SECS,
                )
                .into_response(),
            )
        }
    }
}

async fn bind(app: &App, device_id: &str, proven: Proven, now: u64) -> Option<Response> {
    let admission = app
        .proofs
        .recent
        .admit(device_id, &proven.jti, proven.iat, now);

    if admission != Admission::Fresh {
        tracing::warn!(
            device = device_id,
            ?admission,
            "unbound device proof not admitted"
        );

        return None;
    }

    match app
        .proofs
        .bind(&app.store, device_id, proven.key, now)
        .await
    {
        Ok(stored) if stored == proven.key => None,
        Ok(_) => Some(refuse(device_id, ProofRefusal::WrongKey)),
        Err(error) => {
            tracing::error!(%error, device = device_id, "cannot store the device key");
            Some(unavailable(app))
        }
    }
}

fn refuse(device_id: &str, refusal: ProofRefusal) -> Response {
    tracing::warn!(device = device_id, ?refusal, "refused a device proof");

    ApiError::new(
        None,
        ErrorCode::Unauthorized,
        "this device must sign its requests",
    )
    .into_response()
}

fn unavailable(app: &App) -> Response {
    ApiError::persistence(
        app.environment_id(),
        "cannot check this device right now; retry",
    )
    .into_response()
}

#[cfg(test)]
#[path = "proof-gate-tests.rs"]
mod tests;
