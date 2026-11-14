use markhor_contract::adapter::AdapterNote;
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::ids::ConversationId;

use super::ParkedMasks;
use crate::secrets::mask_stream::SecretMask;

const SECRET: &str = "ghp_0123456789abcdef";

fn listed(conversation_id: ConversationId, tasks: Vec<BackgroundTask>) -> AdapterNote {
    AdapterNote::BackgroundTasks {
        conversation_id,
        tasks,
    }
}

fn command(text: &str) -> BackgroundTask {
    BackgroundTask {
        id: "t1".to_owned(),
        kind: BackgroundTaskKind::Command,
        description: text.to_owned(),
    }
}

#[test]
fn a_task_description_is_masked_like_any_parked_text() {
    let chat = ConversationId::new_v7();
    let masks = ParkedMasks::default();

    masks.set(chat, &SecretMask::new(&[SECRET.to_owned()], 1));

    let shown = format!(
        "{:?}",
        masks.mask(listed(chat, vec![command(&format!("curl -H {SECRET}"))]))
    );

    assert!(!shown.contains("0123"), "{shown}");
    assert!(shown.contains("***"), "{shown}");
}

#[test]
fn a_chat_with_no_mask_never_shows_a_task_list() {
    let masks = ParkedMasks::default();
    let chat = ConversationId::new_v7();

    assert_eq!(masks.mask(listed(chat, vec![command("pnpm dev")])), None);
}

#[test]
fn an_empty_list_and_awake_pass_without_a_mask() {
    let masks = ParkedMasks::default();
    let chat = ConversationId::new_v7();
    let empty = listed(chat, Vec::new());
    let awake = AdapterNote::Awake {
        conversation_id: chat,
        awake: true,
    };

    assert_eq!(masks.mask(empty.clone()), Some(empty));
    assert_eq!(masks.mask(awake.clone()), Some(awake));
}
