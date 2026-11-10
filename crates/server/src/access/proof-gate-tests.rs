use super::*;
use crate::access::proof_test_signer::{new_key, public_key};

fn proven(key: PublicKey) -> Proven {
    Proven {
        key,
        jti: "0123456789abcdef".to_owned(),
        iat: 1,
    }
}

#[test]
fn an_unbound_device_without_a_proof_still_passes() {
    assert!(matches!(decide(None, None), Gate::Pass));
}

#[test]
fn an_unbound_device_binds_on_a_valid_proof_and_ignores_a_bad_one() {
    let key = public_key(&new_key());

    assert!(matches!(decide(None, Some(Ok(proven(key)))), Gate::Bind(p) if p.key == key));
    assert!(matches!(
        decide(None, Some(Err(ProofRefusal::Stale))),
        Gate::Ignore(ProofRefusal::Stale)
    ));
}

#[test]
fn a_bound_device_needs_a_valid_proof_from_its_own_key() {
    let bound = public_key(&new_key());
    let other = public_key(&new_key());

    assert!(matches!(
        decide(Some(&bound), None),
        Gate::Refuse(ProofRefusal::Missing)
    ));
    assert!(matches!(
        decide(Some(&bound), Some(Err(ProofRefusal::BadSignature))),
        Gate::Refuse(ProofRefusal::BadSignature)
    ));
    assert!(matches!(
        decide(Some(&bound), Some(Ok(proven(other)))),
        Gate::Refuse(ProofRefusal::WrongKey)
    ));
    assert!(matches!(
        decide(Some(&bound), Some(Ok(proven(bound)))),
        Gate::Accept(_)
    ));
}

#[test]
fn the_proof_path_keeps_the_query_and_drops_an_empty_one() {
    for (uri, path) in [
        ("/v1/events?after=3", "/v1/events?after=3"),
        ("/v1/events?", "/v1/events"),
        ("/v1/a%20b", "/v1/a%20b"),
        ("http://mac.test:4000/v1/x?y=1", "/v1/x?y=1"),
    ] {
        assert_eq!(proof_path(&uri.parse().unwrap()), path);
    }
}
