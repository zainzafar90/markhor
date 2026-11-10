use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use base64ct::{Base64UrlUnpadded, Encoding};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use rand_core::OsRng;
use serde_json::json;
use sha2::{Digest, Sha256};

static JTI: AtomicU64 = AtomicU64::new(0);

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn encode(bytes: &[u8]) -> String {
    Base64UrlUnpadded::encode_string(bytes)
}

pub fn proof_at(key: &SigningKey, method: &str, path: &str, token: &str, iat: u64) -> String {
    let point = key.verifying_key().to_encoded_point(false);
    let jwk = json!({
        "kty": "EC",
        "crv": "P-256",
        "x": encode(point.x().unwrap()),
        "y": encode(point.y().unwrap()),
    });
    let jti = format!("proof-{:016}", JTI.fetch_add(1, Ordering::SeqCst));
    let claims = json!({
        "htm": method,
        "htu": path,
        "iat": iat,
        "jti": jti,
        "ath": encode(&Sha256::digest(token.as_bytes())),
    });
    let head = encode(
        json!({ "typ": "dpop+jwt", "alg": "ES256", "jwk": jwk })
            .to_string()
            .as_bytes(),
    );
    let body = encode(claims.to_string().as_bytes());
    let signature: Signature = key.sign(format!("{head}.{body}").as_bytes());

    format!("{head}.{body}.{}", encode(&signature.to_bytes()))
}

pub fn proof(key: &SigningKey, method: &str, path: &str, token: &str) -> String {
    proof_at(key, method, path, token, now())
}

pub fn new_key() -> SigningKey {
    SigningKey::random(&mut OsRng)
}
