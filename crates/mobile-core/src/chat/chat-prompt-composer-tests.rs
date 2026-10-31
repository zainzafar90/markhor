use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_delivery_kit::{down, ok, rig_with_pages};
use crate::chat::chat_delivery_pages_kit::{page_of, user_block};
use crate::ffi::ffi_records_chat::ChatChangeSet;
use crate::ffi::ffi_traits::ChatListener;

#[derive(Default)]
struct Seen(Mutex<Vec<ChatChangeSet>>);

impl ChatListener for Seen {
    fn on_chat_change(&self, changes: ChatChangeSet) {
        self.0.lock().unwrap().push(changes);
    }
}

#[tokio::test]
async fn learning_the_active_prompt_from_an_older_page_refreshes_the_composer() {
    let page = page_of(&[user_block(
        CommandId::new_v7(),
        "/compact",
        CommandStatus::Running,
    )]);
    let rig = rig_with_pages(move |request, _| match request.path.contains("/blocks") {
        true => ok(&serde_json::to_string(&page).unwrap()),
        false => down(),
    });
    let seen = Arc::new(Seen::default());
    let _sub = rig.ctx.notifier.subscribe(seen.clone()).unwrap();

    tokio::time::sleep(Duration::from_millis(150)).await;

    {
        let mut state = rig.ctx.lock();

        state.running = true;
        state.turn_text = None;
        state.live.next_before = Some(1);
        state.live.generation = Some(1);
    }

    seen.0.lock().unwrap().clear();
    rig.ctx.load_older_real().await.unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;

    assert_eq!(rig.ctx.lock().turn_text.as_deref(), Some("/compact"));
    assert!(seen.0.lock().unwrap().iter().any(|set| set.composer));
}
