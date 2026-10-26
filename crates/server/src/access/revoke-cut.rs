use std::path::PathBuf;
use std::time::Duration;

use axum::body::Body;
use axum::http::header;
use axum::response::Response;
use futures::StreamExt;

use crate::access::device_capability::Capability;
use crate::access::device_store::device_state;

pub const REVOKE_RECHECK: Duration = Duration::from_secs(5);

fn still_allowed(
    data_dir: &std::path::Path,
    token: &str,
    required: Option<Capability>,
) -> Result<bool, String> {
    Ok(device_state(data_dir, token)?
        .is_some_and(|state| required.is_none_or(|capability| state.capabilities.has(capability))))
}

/* revoking a device also ends its open streams */
pub fn end_stream_on_revoke(
    response: Response,
    data_dir: PathBuf,
    token: String,
    required: Option<Capability>,
) -> Response {
    let is_stream = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"text/event-stream"));

    if !is_stream {
        return response;
    }

    let (parts, body) = response.into_parts();
    let revoked = async move {
        loop {
            tokio::time::sleep(REVOKE_RECHECK).await;

            match still_allowed(&data_dir, &token, required) {
                Ok(true) => {}
                Ok(false) => {
                    tracing::info!(
                        ?required,
                        "device revoked or switched off; ending its stream"
                    );
                    return;
                }
                Err(error) => {
                    tracing::warn!(%error, "cannot recheck device; ending its event stream");
                    return;
                }
            }
        }
    };
    let stream = body.into_data_stream().take_until(revoked);

    Response::from_parts(parts, Body::from_stream(stream))
}
