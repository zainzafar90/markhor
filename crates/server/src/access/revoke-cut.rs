use std::path::PathBuf;
use std::time::Duration;

use axum::body::Body;
use axum::http::header;
use axum::response::Response;
use futures::StreamExt;

use crate::access::device_store::{device_is_active, device_terminal_enabled};
use crate::access::device_token::device_id_of;

pub const REVOKE_RECHECK: Duration = Duration::from_secs(5);

/* what a stream needs to stay open */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamAccess {
    Device,
    Terminal,
}

fn still_allowed(
    data_dir: &std::path::Path,
    token: &str,
    access: StreamAccess,
) -> Result<bool, String> {
    if !device_is_active(data_dir, token)? {
        return Ok(false);
    }

    match access {
        StreamAccess::Device => Ok(true),
        StreamAccess::Terminal => match device_id_of(token) {
            Some(id) => device_terminal_enabled(data_dir, id),
            None => Ok(false),
        },
    }
}

/* revoking a device also ends its open streams */
pub fn end_stream_on_revoke(
    response: Response,
    data_dir: PathBuf,
    token: String,
    access: StreamAccess,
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

            match still_allowed(&data_dir, &token, access) {
                Ok(true) => {}
                Ok(false) => {
                    tracing::info!(?access, "device revoked or switched off; ending its stream");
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
