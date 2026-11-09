use std::sync::Arc;

use crate::ffi::ffi_error::CoreError;
use crate::fleet::fleet_kit::{Vaults, open};
use crate::fleet::fleet_slot::PRIMARY;

const CHAT: &str = "01920000-0000-7000-8000-0000000000aa";

#[tokio::test]
async fn a_replaced_server_refuses_ids_of_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    vaults.paired(PRIMARY, "https://mac.test");

    let fleet = open(dir.path(), &vaults);
    let ticket = fleet.pairing_ticket(PRIMARY.to_owned()).unwrap();
    let client = fleet.client(PRIMARY.to_owned()).unwrap();
    let old = Some("an-older-credential".to_owned());

    for refused in [
        client.stop_run(CHAT.into(), old.clone()).await,
        client.mark_seen(CHAT.into(), old.clone()).await,
        client.shelve(CHAT.into(), old.clone()).await,
        client.unshelve(CHAT.into(), old.clone()).await,
        client.skip_question(CHAT.into(), old.clone()).await,
        client.decide_approval(CHAT.into(), true, old.clone()).await,
        client
            .answer_question(CHAT.into(), Vec::new(), old.clone())
            .await,
        client
            .approval_detail(CHAT.into(), old.clone())
            .await
            .map(|_| ()),
        client
            .question_detail(CHAT.into(), old.clone())
            .await
            .map(|_| ()),
        client.open_chat(CHAT.into(), old.clone()).map(|_| ()),
    ] {
        assert!(matches!(
            refused,
            Err(CoreError::Invalid { reason }) if reason.contains("replaced")
        ));
    }

    let current = client.stop_run(CHAT.into(), Some(ticket)).await;

    assert!(!matches!(current, Err(CoreError::Invalid { .. })));
}
