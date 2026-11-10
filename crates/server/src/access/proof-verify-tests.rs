use serde_json::json;

use super::*;
use crate::access::proof_test_signer::{
    ProofInput, jwk, new_key, public_key, sign_parts, sign_proof,
};

const TOKEN: &str = "markhor_a1a1a1a1a1a1_secret";
const NOW: u64 = 1_800_000_000;

fn input(iat: u64) -> ProofInput<'static> {
    ProofInput {
        method: "GET",
        path: "/v1/conversations?limit=5",
        token: TOKEN,
        iat,
        jti: "0123456789abcdef-jti",
    }
}

fn target<'a>(method: &'a str, path: &'a str, token: &'a str) -> ProofTarget<'a> {
    ProofTarget {
        method,
        path,
        token,
        now_unix: NOW,
    }
}

fn plain() -> ProofTarget<'static> {
    target("GET", "/v1/conversations?limit=5", TOKEN)
}

#[test]
fn a_fresh_proof_for_this_request_is_accepted_with_its_key() {
    let key = new_key();
    let proven = verify_proof(&sign_proof(&key, &input(NOW)), &plain()).unwrap();

    assert_eq!(proven.key, public_key(&key));
    assert_eq!(proven.jti, "0123456789abcdef-jti");
    assert_eq!(proven.iat, NOW);
}

#[test]
fn another_method_path_query_or_token_is_refused() {
    let proof = sign_proof(&new_key(), &input(NOW));

    for (wrong, expected) in [
        (
            target("POST", "/v1/conversations?limit=5", TOKEN),
            ProofRefusal::WrongRequest,
        ),
        (
            target("GET", "/v1/conversations", TOKEN),
            ProofRefusal::WrongRequest,
        ),
        (
            target("GET", "/v1/conversations?limit=6", TOKEN),
            ProofRefusal::WrongRequest,
        ),
        (
            target("GET", "/v1/conversations?limit=5", "markhor_other"),
            ProofRefusal::WrongToken,
        ),
    ] {
        assert_eq!(verify_proof(&proof, &wrong).unwrap_err(), expected);
    }
}

#[test]
fn a_proof_outside_the_skew_is_stale() {
    let key = new_key();

    for iat in [NOW - PROOF_SKEW_SECS - 1, NOW + PROOF_SKEW_SECS + 1] {
        let refused = verify_proof(&sign_proof(&key, &input(iat)), &plain());

        assert_eq!(refused.unwrap_err(), ProofRefusal::Stale);
    }

    for iat in [NOW - PROOF_SKEW_SECS, NOW + PROOF_SKEW_SECS] {
        assert!(verify_proof(&sign_proof(&key, &input(iat)), &plain()).is_ok());
    }
}

#[test]
fn a_signature_from_another_key_is_refused() {
    let shown = new_key();
    let signer = new_key();
    let header = json!({ "typ": "dpop+jwt", "alg": "ES256", "jwk": jwk(&shown) });
    let claims = json!({
        "htm": "GET",
        "htu": "/v1/conversations?limit=5",
        "iat": NOW,
        "jti": "0123456789abcdef-jti",
        "ath": token_hash(TOKEN),
    });
    let forged = sign_parts(&signer, &header, &claims);

    assert_eq!(
        verify_proof(&forged, &plain()).unwrap_err(),
        ProofRefusal::BadSignature
    );
}

#[test]
fn a_tampered_claim_breaks_the_signature() {
    let proof = sign_proof(&new_key(), &input(NOW));
    let parts: Vec<&str> = proof.split('.').collect();
    let other = sign_proof(&new_key(), &input(NOW + 1));
    let other_body = other.split('.').nth(1).unwrap();
    let tampered = format!("{}.{other_body}.{}", parts[0], parts[2]);

    assert_eq!(
        verify_proof(&tampered, &plain()).unwrap_err(),
        ProofRefusal::BadSignature
    );
}

#[test]
fn junk_private_keys_and_wrong_algorithms_are_malformed() {
    let key = new_key();
    let mut with_private = jwk(&key);

    with_private["d"] = json!("AAAA");

    let claims = json!({
        "htm": "GET",
        "htu": "/v1/conversations?limit=5",
        "iat": NOW,
        "jti": "0123456789abcdef-jti",
        "ath": token_hash(TOKEN),
    });
    let bad_headers = [
        json!({ "typ": "dpop+jwt", "alg": "ES256", "jwk": with_private }),
        json!({ "typ": "dpop+jwt", "alg": "none", "jwk": jwk(&key) }),
        json!({ "typ": "jwt", "alg": "ES256", "jwk": jwk(&key) }),
    ];

    for header in bad_headers {
        let proof = sign_parts(&key, &header, &claims);

        assert_eq!(
            verify_proof(&proof, &plain()).unwrap_err(),
            ProofRefusal::Malformed
        );
    }

    for junk in ["", "a.b", "a.b.c.d", &"x".repeat(4096)] {
        assert_eq!(
            verify_proof(junk, &plain()).unwrap_err(),
            ProofRefusal::Malformed
        );
    }
}

#[test]
fn a_short_or_odd_jti_is_malformed() {
    let key = new_key();

    for jti in ["short", "has space in it here", "x/y/z/0123456789ab"] {
        let proof = sign_proof(&key, &ProofInput { jti, ..input(NOW) });

        assert_eq!(
            verify_proof(&proof, &plain()).unwrap_err(),
            ProofRefusal::Malformed
        );
    }
}

/* made by apps/web buildProof with WebCrypto */
const WEB_PROOF: &str = concat!(
    "eyJ0eXAiOiJkcG9wK2p3dCIsImFsZyI6IkVTMjU2IiwiandrIjp7Imt0eSI6IkVDIiwiY3J2IjoiUC0yNTYiLCJ4IjoiWFQ2eUFZLW1WcDRFVUpITlQ0V1BlZzhDS1V4ZlNPZW0waDBsVUczdEtXWSIsInkiOiI4LXg5eTNoUVdoZDNHenNjcldzSlRueFJVN2VtV2QtZ20zLWJJcGFFckVvIn19.",
    "eyJodG0iOiJHRVQiLCJodHUiOiIvdjEvZXZlbnRzP2FmdGVyPTAiLCJpYXQiOjE4MDAwMDAwMDAsImp0aSI6IndlYmNyeXB0by1maXh0dXJlLTAwMDEiLCJhdGgiOiJXVE80V0JkQ0VPQ3RSSFZBQXlucC1PUmtzTGs4YzhIeGpDbnNzWnBWTVo0In0.",
    "japyMym803a-9SswxqZbeAiE1p05tCOzXvvLTOxP8bQd8jsD7ZCwbj3Sxo7Gu6J3XNqs5MWjrSgvloGmKxFHAg",
);

#[test]
fn a_proof_signed_by_the_web_client_verifies() {
    let target = target("GET", "/v1/events?after=0", TOKEN);
    let proven = verify_proof(WEB_PROOF, &target).unwrap();

    assert_eq!(proven.jti, "webcrypto-fixture-0001");
    assert_eq!(
        verify_proof(
            WEB_PROOF,
            &ProofTarget {
                method: "POST",
                ..target
            }
        )
        .unwrap_err(),
        ProofRefusal::WrongRequest
    );
}
