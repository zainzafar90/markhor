use super::*;

#[test]
fn pairing_code_works_once_and_never_after_expiry() {
    let dir = tempfile::tempdir().unwrap();
    let code = start_pairing(dir.path(), "phone", 1_000).unwrap();
    let late = start_pairing(dir.path(), "tablet", 1_000).unwrap();
    let minted = claim_pairing(dir.path(), &code, 1_001).unwrap().unwrap();

    assert!(device_is_active(dir.path(), &minted.token).unwrap());
    assert!(claim_pairing(dir.path(), &code, 1_002).unwrap().is_none());
    assert!(
        claim_pairing(dir.path(), &late, 1_000 + PAIRING_TTL_SECS)
            .unwrap()
            .is_none()
    );
}

#[test]
fn revoked_device_stops_matching_and_others_stay() {
    let dir = tempfile::tempdir().unwrap();
    let kept = mint_device(dir.path(), "hub").unwrap();
    let gone = mint_device(dir.path(), "old phone").unwrap();

    assert!(revoke_device(dir.path(), &gone.device_id).unwrap());
    assert!(!revoke_device(dir.path(), &gone.device_id).unwrap());
    assert!(!device_is_active(dir.path(), &gone.token).unwrap());
    assert!(device_is_active(dir.path(), &kept.token).unwrap());
}
