/* ported from T3 Code (MIT): packages/shared/src/dpop.ts */
use base64ct::{Base64UrlUnpadded, Encoding};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::access::token::same_secret;

pub const PROOF_HEADER: &str = "dpop";
/* proofs carry the device clock */
pub const PROOF_SKEW_SECS: u64 = 120;
const PROOF_MAX_BYTES: usize = 2048;
const COORDINATE_BYTES: usize = 32;

/* uncompressed SEC1 point: 0x04, x, y */
pub type PublicKey = [u8; 65];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofRefusal {
    Missing,
    Malformed,
    WrongKey,
    BadSignature,
    WrongRequest,
    WrongToken,
    Stale,
    Replayed,
}

pub struct ProofTarget<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub token: &'a str,
    pub now_unix: u64,
}

#[derive(Debug)]
pub struct Proven {
    pub key: PublicKey,
    pub jti: String,
    pub iat: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProofHeader {
    typ: String,
    alg: String,
    jwk: ProofJwk,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProofJwk {
    kty: String,
    crv: String,
    x: String,
    y: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProofClaims {
    htm: String,
    htu: String,
    iat: u64,
    jti: String,
    ath: String,
}

/* compact JWS: header.claims.signature, ES256 */
pub fn verify_proof(proof: &str, target: &ProofTarget) -> Result<Proven, ProofRefusal> {
    if proof.len() > PROOF_MAX_BYTES {
        return Err(ProofRefusal::Malformed);
    }

    let mut parts = proof.split('.');
    let (Some(head), Some(body), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(ProofRefusal::Malformed);
    };
    let header: ProofHeader = decode_json(head)?;
    let claims: ProofClaims = decode_json(body)?;

    if header.typ != "dpop+jwt" || header.alg != "ES256" {
        return Err(ProofRefusal::Malformed);
    }

    let key = public_key(&header.jwk)?;
    let verifying = VerifyingKey::from_sec1_bytes(&key).map_err(|_| ProofRefusal::Malformed)?;
    let signature = decode(signature)
        .and_then(|bytes| Signature::from_slice(&bytes).map_err(|_| ProofRefusal::Malformed))?;
    let signed = &proof[..head.len() + 1 + body.len()];

    verifying
        .verify(signed.as_bytes(), &signature)
        .map_err(|_| ProofRefusal::BadSignature)?;
    check_claims(&claims, target)?;

    Ok(Proven {
        key,
        jti: claims.jti,
        iat: claims.iat,
    })
}

pub fn token_hash(token: &str) -> String {
    Base64UrlUnpadded::encode_string(&Sha256::digest(token.as_bytes()))
}

fn check_claims(claims: &ProofClaims, target: &ProofTarget) -> Result<(), ProofRefusal> {
    if !is_jti(&claims.jti) {
        return Err(ProofRefusal::Malformed);
    }

    if claims.htm != target.method || claims.htu != target.path {
        return Err(ProofRefusal::WrongRequest);
    }

    if !same_secret(&token_hash(target.token), &claims.ath) {
        return Err(ProofRefusal::WrongToken);
    }

    if claims.iat.abs_diff(target.now_unix) > PROOF_SKEW_SECS {
        return Err(ProofRefusal::Stale);
    }

    Ok(())
}

fn is_jti(jti: &str) -> bool {
    (16..=64).contains(&jti.len())
        && jti
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn public_key(jwk: &ProofJwk) -> Result<PublicKey, ProofRefusal> {
    if jwk.kty != "EC" || jwk.crv != "P-256" {
        return Err(ProofRefusal::Malformed);
    }

    let x = decode(&jwk.x)?;
    let y = decode(&jwk.y)?;

    if x.len() != COORDINATE_BYTES || y.len() != COORDINATE_BYTES {
        return Err(ProofRefusal::Malformed);
    }

    let mut key = [0u8; 65];

    key[0] = 0x04;
    key[1..33].copy_from_slice(&x);
    key[33..].copy_from_slice(&y);

    Ok(key)
}

fn decode(text: &str) -> Result<Vec<u8>, ProofRefusal> {
    Base64UrlUnpadded::decode_vec(text).map_err(|_| ProofRefusal::Malformed)
}

fn decode_json<T: DeserializeOwned>(text: &str) -> Result<T, ProofRefusal> {
    serde_json::from_slice(&decode(text)?).map_err(|_| ProofRefusal::Malformed)
}

#[cfg(test)]
#[path = "proof-verify-tests.rs"]
mod tests;
