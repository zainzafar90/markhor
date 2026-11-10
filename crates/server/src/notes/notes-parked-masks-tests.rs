use markhor_contract::adapter::AdapterNote;
use markhor_contract::ids::ConversationId;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};

use super::ParkedMasks;
use crate::secrets::mask_fields::agent_secrets;
use crate::secrets::mask_stream::SecretMask;

const SECRET: &str = "ghp_0123456789abcdef";

fn reply(conversation_id: ConversationId) -> AdapterNote {
    AdapterNote::ParkedReply {
        conversation_id,
        text: format!("done {SECRET}"),
    }
}

#[test]
fn parked_notes_carry_the_masked_text_of_their_own_chat() {
    let (chat, other) = (ConversationId::new_v7(), ConversationId::new_v7());
    let masks = ParkedMasks::default();

    masks.set(chat, &SecretMask::new(&[SECRET.to_owned()], 1));
    masks.set(chat, &SecretMask::new(&[], 1));

    let tool = masks.mask(AdapterNote::ParkedToolCall {
        conversation_id: chat,
        text: format!("Used Bash: echo {SECRET}"),
    });
    let child = masks.mask(AdapterNote::ParkedSubagent {
        conversation_id: chat,
        update: SubagentUpdate {
            tool_id: "t1".into(),
            task_id: "k1".into(),
            status: SubagentStatus::Completed,
            description: format!("use {SECRET}"),
            summary: Some(SECRET.into()),
            last_tool: Some(SECRET.into()),
            tool_uses: 1,
            total_tokens: 1,
        },
    });
    let shown = format!("{:?}{tool:?}{child:?}", masks.mask(reply(chat)));

    assert!(!shown.contains("0123"), "{shown}");
    assert_eq!(shown.matches("***").count(), 5, "{shown}");
    assert_eq!(masks.mask(reply(other)), reply(other));
}

#[test]
fn a_squashed_multiline_secret_cut_at_the_clip_is_masked() {
    let chat = ConversationId::new_v7();
    let masks = ParkedMasks::default();
    let call = |text: &str| {
        masks.mask(AdapterNote::ParkedToolCall {
            conversation_id: chat,
            text: text.to_owned(),
        })
    };

    masks.set(
        chat,
        &agent_secrets(&["ghp_0123\n  456789abcdef".to_owned()]),
    );

    let shown = format!(
        "{:?}{:?}",
        call("Used Bash: echo ghp_0123 456789abcdef; ls"),
        call("Used Bash: echo ghp_0123 4567…"),
    );

    assert!(
        !shown.contains("0123") && !shown.contains("4567"),
        "{shown}"
    );
    assert!(
        shown.contains("echo ***; ls") && shown.contains("echo ***…"),
        "{shown}"
    );
}
