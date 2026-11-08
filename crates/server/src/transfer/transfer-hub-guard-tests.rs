#![allow(clippy::unwrap_used)]

use markhor_contract::reply::ErrorCode;

use super::hold_if_hub;
use crate::access::device_hub::mint_hub_device;
use crate::access::device_store::revoke_device;
use crate::op_error::OpError;

#[test]
fn a_revoked_hub_device_cannot_take_the_write_slot() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_hub_device(dir.path(), "vps").unwrap();

    assert!(hold_if_hub(dir.path(), &minted.device_id).is_ok());
    assert!(revoke_device(dir.path(), &minted.device_id).unwrap());

    let refused = hold_if_hub(dir.path(), &minted.device_id).err().unwrap();

    assert!(matches!(refused.code(), ErrorCode::HubOnly), "{refused}");
    assert!(matches!(refused, OpError::Rejected { .. }));
}

#[test]
fn a_revoke_waits_while_the_write_slot_is_held() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_hub_device(dir.path(), "vps").unwrap();
    let held = hold_if_hub(dir.path(), &minted.device_id).unwrap();
    let path = dir.path().to_owned();
    let id = minted.device_id.clone();
    let revoke = std::thread::spawn(move || revoke_device(&path, &id));

    std::thread::sleep(std::time::Duration::from_millis(200));

    assert!(!revoke.is_finished(), "the revoke ran under a held write");

    drop(held);

    assert!(revoke.join().unwrap().unwrap());
}
