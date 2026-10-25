use axum::http::Uri;
use base64ct::{Base64UrlUnpadded, Encoding};
use p256::ecdsa::Signature;
use p256::ecdsa::signature::Signer;

use crate::push::vapid_key::VapidKey;

/* Apple rejects a non mailto/https sub */
pub const CONTACT: &str = "mailto:push@example.com";
const VALID_FOR_SECS: u64 = 12 * 60 * 60;

/* the push service origin, default port omitted */
pub fn audience(endpoint: &Uri) -> Option<String> {
    let scheme = endpoint.scheme_str()?;
    let host = endpoint.host()?;

    Some(match endpoint.port_u16() {
        Some(port) if !(scheme == "https" && port == 443) => format!("{scheme}://{host}:{port}"),
        _ => format!("{scheme}://{host}"),
    })
}

/* RFC 8292 Authorization header value */
pub fn vapid_header(key: &VapidKey, endpoint: &Uri, now_unix: u64) -> Result<String, String> {
    let aud = audience(endpoint).ok_or("push endpoint has no origin")?;
    let header = encode(br#"{"typ":"JWT","alg":"ES256"}"#);
    let claims = serde_json::json!({
        "aud": aud,
        "exp": now_unix + VALID_FOR_SECS,
        "sub": CONTACT,
    });
    let input = format!("{header}.{}", encode(claims.to_string().as_bytes()));
    let signature: Signature = key.signing().sign(input.as_bytes());

    Ok(format!(
        "vapid t={input}.{}, k={}",
        encode(&signature.to_bytes()),
        key.public_key()
    ))
}

fn encode(bytes: &[u8]) -> String {
    Base64UrlUnpadded::encode_string(bytes)
}

#[cfg(test)]
mod tests {
    use p256::ecdsa::signature::Verifier;
    use p256::ecdsa::{SigningKey, VerifyingKey};
    use rand_core::OsRng;

    use super::*;

    #[test]
    fn header_is_a_jwt_the_push_service_can_verify_with_the_public_key() {
        let key = VapidKey::new(SigningKey::random(&mut OsRng));
        let endpoint: Uri = "https://web.push.apple.com:443/QGx-abc".parse().unwrap();
        let header = vapid_header(&key, &endpoint, 1_000).unwrap();
        let (token, public) = header
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split_once(", k="))
            .unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        let verifying =
            VerifyingKey::from_sec1_bytes(&Base64UrlUnpadded::decode_vec(public).unwrap()).unwrap();
        let signature =
            Signature::from_slice(&Base64UrlUnpadded::decode_vec(parts[2]).unwrap()).unwrap();
        let claims: serde_json::Value =
            serde_json::from_slice(&Base64UrlUnpadded::decode_vec(parts[1]).unwrap()).unwrap();

        assert_eq!(public, key.public_key());
        verifying
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .unwrap();
        assert_eq!(claims["aud"], "https://web.push.apple.com");
        assert_eq!(claims["exp"], 1_000 + VALID_FOR_SECS);
        assert_eq!(claims["sub"], CONTACT);
    }

    #[test]
    fn audience_keeps_a_non_default_port() {
        let endpoint: Uri = "https://push.test:8443/x".parse().unwrap();

        assert_eq!(audience(&endpoint).unwrap(), "https://push.test:8443");
    }

    #[test]
    fn an_endpoint_without_an_origin_gets_no_header() {
        let key = VapidKey::new(SigningKey::random(&mut OsRng));

        assert!(vapid_header(&key, &"/relative".parse().unwrap(), 1).is_err());
    }
}
