use std::sync::Mutex;

use markhor_contract::ids::ConversationId;

use super::Claim;
use crate::newchat::newchat_memo::Memo;

#[test]
fn held_claims_under_the_callers_guard_and_drop_releases() {
    let memo = Mutex::new(Memo::default());
    let chat = ConversationId::new_v7();
    let claim = {
        let mut guard = memo.lock().unwrap();
        Claim::held(&memo, &mut guard, chat)
    };

    assert!(memo.lock().unwrap().is_claimed(chat));

    drop(claim);

    assert!(!memo.lock().unwrap().is_claimed(chat));
}

#[test]
fn commit_keeps_the_claim() {
    let memo = Mutex::new(Memo::default());
    let chat = ConversationId::new_v7();
    let claim = Claim::held(&memo, &mut memo.lock().unwrap(), chat);

    claim.commit();

    assert!(memo.lock().unwrap().is_claimed(chat));
}
