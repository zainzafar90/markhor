use base64ct::{Base64UrlUnpadded, Encoding};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use rand_core::OsRng;
use serde_json::{Value, json};

use crate::access::proof_verify::{PublicKey, token_hash};

pub struct ProofInput<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub token: &'a str,
    pub iat: u64,
    pub jti: &'a str,
}

pub fn new_key() -> SigningKey {
    SigningKey::random(&mut OsRng)
}

pub fn public_key(key: &SigningKey) -> PublicKey {
    let point = key.verifying_key().to_encoded_point(false);

    PublicKey::try_from(point.as_bytes()).unwrap()
}

pub fn jwk(key: &SigningKey) -> Value {
    let point = key.verifying_key().to_encoded_point(false);

    json!({
        "kty": "EC",
        "crv": "P-256",
        "x": Base64UrlUnpadded::encode_string(point.x().unwrap()),
        "y": Base64UrlUnpadded::encode_string(point.y().unwrap()),
    })
}

pub fn sign_parts(key: &SigningKey, header: &Value, claims: &Value) -> String {
    let head = encode(header);
    let body = encode(claims);
    let signature: Signature = key.sign(format!("{head}.{body}").as_bytes());

    format!(
        "{head}.{body}.{}",
        Base64UrlUnpadded::encode_string(&signature.to_bytes())
    )
}

pub fn sign_proof(key: &SigningKey, input: &ProofInput) -> String {
    let header = json!({ "typ": "dpop+jwt", "alg": "ES256", "jwk": jwk(key) });
    let claims = json!({
        "htm": input.method,
        "htu": input.path,
        "iat": input.iat,
        "jti": input.jti,
        "ath": token_hash(input.token),
    });

    sign_parts(key, &header, &claims)
}

fn encode(value: &Value) -> String {
    Base64UrlUnpadded::encode_string(value.to_string().as_bytes())
}
