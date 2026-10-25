use std::time::Duration;

use axum::http::{HeaderValue, Request, Uri, header};
use base64ct::{Base64UrlUnpadded, Encoding};
use web_push_native::{Auth, WebPushBuilder};

use crate::push::input::PushTarget;
use crate::push::notice::PushNotice;
use crate::push::vapid_jwt::vapid_header;
use crate::push::vapid_key::VapidKey;

/* a phone off overnight still gets it */
pub const PUSH_TTL: Duration = Duration::from_secs(12 * 60 * 60);

/* RFC 8291 aes128gcm body plus RFC 8030/8292 headers */
pub fn push_request(
    key: &VapidKey,
    target: &PushTarget,
    notice: &PushNotice,
    now_unix: u64,
) -> Result<Request<Vec<u8>>, String> {
    let endpoint: Uri = target
        .endpoint
        .parse()
        .map_err(|_| "stored endpoint is not a URL".to_owned())?;
    let ua_public = p256::PublicKey::from_sec1_bytes(&decode(&target.p256dh)?)
        .map_err(|_| "stored p256dh is not a P-256 key".to_owned())?;
    let auth = Auth::from_exact_iter(decode(&target.auth)?)
        .ok_or_else(|| "stored auth is not 16 bytes".to_owned())?;
    let payload =
        serde_json::to_vec(notice).map_err(|error| format!("cannot encode notice: {error}"))?;
    let mut request = WebPushBuilder::new(endpoint.clone(), ua_public, auth)
        .with_valid_duration(PUSH_TTL)
        .build(payload)
        .map_err(|error| format!("cannot encrypt notice: {error}"))?;
    let authorization = vapid_header(key, &endpoint, now_unix)?;
    let headers = request.headers_mut();

    headers.insert(header::AUTHORIZATION, value(&authorization)?);
    headers.insert("topic", value(&notice.topic())?);
    headers.insert(
        "urgency",
        HeaderValue::from_static(if notice.urgent() { "high" } else { "normal" }),
    );

    Ok(request)
}

fn decode(text: &str) -> Result<Vec<u8>, String> {
    Base64UrlUnpadded::decode_vec(text).map_err(|_| "stored key is not base64url".to_owned())
}

fn value(text: &str) -> Result<HeaderValue, String> {
    HeaderValue::from_str(text).map_err(|_| "header value is not ascii".to_owned())
}

#[cfg(test)]
#[path = "push-encrypt-tests.rs"]
mod tests;
