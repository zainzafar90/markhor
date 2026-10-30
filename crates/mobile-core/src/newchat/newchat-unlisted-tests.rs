use std::sync::Arc;

use markhor_contract::ids::ConversationId;

use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::newchat::newchat_kit::{created, rig};

#[tokio::test(start_paused = true)]
async fn a_created_chat_missing_from_the_list_opens_as_updating() {
    let rig = rig(|_, _| created());
    let id = ConversationId::new_v7().to_string();
    let ctx = open(Arc::clone(&rig.session), &id).unwrap();
    let handle = ChatHandle { ctx };
    let header = handle.header().expect("a header before the list has it");

    assert!(header.updating);
    assert_eq!(header.status, CardStatus::Working);
    assert_eq!(header.conversation_id, id);
    assert!(handle.composer_state(String::new(), 0).is_ok());
}
