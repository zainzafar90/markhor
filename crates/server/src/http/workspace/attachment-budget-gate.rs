use std::time::Duration;

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use futures::StreamExt;
use markhor_contract::attachment::MAX_CHUNK_BYTES;
use markhor_contract::ids::EnvironmentId;

use crate::attachment::budget::UploadBudget;
use crate::http::error::ApiError;

const RETRY_AFTER_SECS: u64 = 1;
/* a 4 MiB chunk on a slow link still moves; a silent socket does not */
const BODY_IDLE: Duration = Duration::from_secs(30);
const BODY_TOTAL: Duration = Duration::from_secs(120);

#[derive(Clone)]
pub struct UploadGate {
    pub budget: UploadBudget,
    pub environment_id: EnvironmentId,
    pub idle: Duration,
    pub total: Duration,
}

impl UploadGate {
    pub fn new(budget: UploadBudget, environment_id: EnvironmentId) -> Self {
        Self {
            budget,
            environment_id,
            idle: BODY_IDLE,
            total: BODY_TOTAL,
        }
    }
}

/* why a body did not arrive whole */
enum Intake {
    TooLarge,
    Stalled,
    Broken,
}

/* a chunk without a length is held at the most it can be */
pub fn declared_bytes(headers: &HeaderMap) -> u32 {
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<usize>().ok())
        .unwrap_or(MAX_CHUNK_BYTES);

    declared.clamp(1, MAX_CHUNK_BYTES) as u32
}

async fn read_body(body: Body, gate: &UploadGate) -> Result<Vec<u8>, Intake> {
    let read = async {
        let mut stream = body.into_data_stream();
        let mut bytes = Vec::new();

        loop {
            match tokio::time::timeout(gate.idle, stream.next()).await {
                Err(_) => return Err(Intake::Stalled),
                Ok(None) => return Ok(bytes),
                Ok(Some(Err(_))) => return Err(Intake::Broken),
                Ok(Some(Ok(piece))) => bytes.extend_from_slice(&piece),
            }

            if bytes.len() > MAX_CHUNK_BYTES {
                return Err(Intake::TooLarge);
            }
        }
    };

    tokio::time::timeout(gate.total, read)
        .await
        .unwrap_or(Err(Intake::Stalled))
}

fn refused_intake(intake: Intake, bytes: u32) -> Response {
    tracing::warn!(bytes, "upload body not received; reservation released");

    match intake {
        Intake::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        Intake::Stalled => StatusCode::REQUEST_TIMEOUT,
        Intake::Broken => StatusCode::BAD_REQUEST,
    }
    .into_response()
}

/* the reservation rides in the request, so the chunk carries it to its write */
pub async fn reserve_upload(
    State(gate): State<UploadGate>,
    request: Request,
    next: Next,
) -> Response {
    let bytes = declared_bytes(request.headers());
    let Ok(held) = gate.budget.reserve(bytes).await else {
        tracing::warn!(bytes, path = %request.uri().path(), "upload budget full");

        return ApiError::rate_limited(
            gate.environment_id,
            "too many uploads in progress, try again",
            RETRY_AFTER_SECS,
        )
        .into_response();
    };
    let (mut parts, body) = request.into_parts();
    let received = match read_body(body, &gate).await {
        Ok(received) => received,
        Err(intake) => return refused_intake(intake, bytes),
    };

    parts.extensions.insert(held);

    next.run(Request::from_parts(parts, Body::from(received)))
        .await
}

#[cfg(test)]
#[path = "attachment-budget-gate-tests.rs"]
mod tests;
