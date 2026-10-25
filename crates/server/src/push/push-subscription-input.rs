use axum::http::Uri;
use base64ct::{Base64UrlUnpadded, Encoding};
use serde::Deserialize;

use crate::op_error::OpError;

const MAX_ENDPOINT_BYTES: usize = 2048;
const AUTH_BYTES: usize = 16;

/* PushSubscription.toJSON() minus expirationTime */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubscribeBody {
    pub endpoint: String,
    pub keys: SubscribeKeys,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubscribeKeys {
    pub p256dh: String,
    pub auth: String,
}

/* a browser endpoint the server may POST to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushTarget {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

pub fn validate_subscription(body: SubscribeBody) -> Result<PushTarget, OpError> {
    let SubscribeBody { endpoint, keys } = body;

    check_endpoint(&endpoint)?;

    let p256dh = decode(&keys.p256dh, "keys.p256dh")?;
    let auth = decode(&keys.auth, "keys.auth")?;

    if p256::PublicKey::from_sec1_bytes(&p256dh).is_err() {
        return Err(OpError::invalid("keys.p256dh is not a P-256 public key"));
    }

    if auth.len() != AUTH_BYTES {
        return Err(OpError::invalid("keys.auth must be 16 bytes"));
    }

    Ok(PushTarget {
        endpoint,
        p256dh: Base64UrlUnpadded::encode_string(&p256dh),
        auth: Base64UrlUnpadded::encode_string(&auth),
    })
}

fn check_endpoint(endpoint: &str) -> Result<(), OpError> {
    if endpoint.len() > MAX_ENDPOINT_BYTES {
        return Err(OpError::invalid("endpoint is too long"));
    }

    let uri: Uri = endpoint
        .parse()
        .map_err(|_| OpError::invalid("endpoint must be a URL"))?;
    let has_userinfo = uri
        .authority()
        .is_some_and(|authority| authority.as_str().contains('@'));

    if uri.scheme_str() != Some("https") || uri.host().is_none() || has_userinfo {
        return Err(OpError::invalid("endpoint must be an https URL"));
    }

    Ok(())
}

/* browsers send base64url, some with padding */
fn decode(text: &str, field: &str) -> Result<Vec<u8>, OpError> {
    Base64UrlUnpadded::decode_vec(text.trim_end_matches('='))
        .map_err(|_| OpError::invalid(format!("{field} must be base64url")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const P256DH: &str =
        "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";
    const AUTH: &str = "BTBZMqHH6r4Tts7J_aSIgg";

    fn body(endpoint: &str, p256dh: &str, auth: &str) -> SubscribeBody {
        SubscribeBody {
            endpoint: endpoint.to_owned(),
            keys: SubscribeKeys {
                p256dh: p256dh.to_owned(),
                auth: auth.to_owned(),
            },
        }
    }

    #[test]
    fn a_browser_subscription_is_accepted_and_padding_is_dropped() {
        let target = validate_subscription(body(
            "https://fcm.googleapis.com/wp/x",
            P256DH,
            "BTBZMqHH6r4Tts7J_aSIgg==",
        ))
        .unwrap();

        assert_eq!(target.p256dh, P256DH);
        assert_eq!(target.auth, AUTH);
    }

    #[test]
    fn only_https_endpoints_without_credentials_are_accepted() {
        for endpoint in [
            "http://push.test/x",
            "https://user@push.test/x",
            "push.test",
            "",
        ] {
            assert!(
                validate_subscription(body(endpoint, P256DH, AUTH)).is_err(),
                "{endpoint}"
            );
        }

        let long = format!("https://push.test/{}", "a".repeat(MAX_ENDPOINT_BYTES));

        assert!(validate_subscription(body(&long, P256DH, AUTH)).is_err());
    }

    #[test]
    fn keys_must_be_a_real_curve_point_and_a_16_byte_secret() {
        let endpoint = "https://push.test/x";

        assert!(validate_subscription(body(endpoint, "AAAA", AUTH)).is_err());
        assert!(validate_subscription(body(endpoint, P256DH, "AAAA")).is_err());
        assert!(validate_subscription(body(endpoint, "not base64!", AUTH)).is_err());
    }
}
