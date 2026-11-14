use markhor_contract::adapter::AdapterNote;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::parked_step::ParkedStep;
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

    let tool = masks.mask(AdapterNote::ParkedStep {
        conversation_id: chat,
        burst_id: RunId::new_v7(),
        step: ParkedStep::Call {
            tool_id: "t1".into(),
            name: "Bash".into(),
            input: format!(r#"{{"command":"echo {SECRET}"}}"#),
        },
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
    masks.set(other, &SecretMask::new(&[], 1));
    assert_eq!(masks.mask(reply(other)), Some(reply(other)));
}

#[test]
fn a_squashed_multiline_secret_cut_at_the_clip_is_masked() {
    let chat = ConversationId::new_v7();
    let masks = ParkedMasks::default();
    let call = |text: &str| {
        masks.mask(AdapterNote::ParkedStep {
            conversation_id: chat,
            burst_id: RunId::new_v7(),
            step: ParkedStep::Result {
                tool_id: "t1".into(),
                is_error: false,
                output: text.to_owned(),
                images: Vec::new(),
            },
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

#[test]
fn a_note_from_a_chat_with_no_mask_is_never_shown() {
    let shown = format!(
        "{:?}",
        ParkedMasks::default().mask(reply(ConversationId::new_v7()))
    );

    assert!(!shown.contains("0123"), "{shown}");
}

#[test]
fn the_previous_runs_secrets_stay_masked_after_a_new_run() {
    let chat = ConversationId::new_v7();
    let masks = ParkedMasks::default();
    let rotated = "glpat-rotated0123";

    masks.set(chat, &SecretMask::new(&[SECRET.to_owned()], 1));
    masks.set(chat, &SecretMask::new(&[rotated.to_owned()], 1));

    let shown = format!(
        "{:?}",
        masks.mask(AdapterNote::ParkedReply {
            conversation_id: chat,
            text: format!("old {SECRET} new {rotated}"),
        })
    );

    assert!(!shown.contains("0123"), "{shown}");
    assert_eq!(shown.matches("***").count(), 2, "{shown}");
}

#[test]
fn a_rotated_secret_stays_masked_for_the_chat() {
    let (chat, other) = (ConversationId::new_v7(), ConversationId::new_v7());
    let masks = ParkedMasks::default();
    let new = agent_secrets(&["ghp_rotated987654321".to_owned()]);

    masks.set(chat, &agent_secrets(&[SECRET.to_owned()]));

    let shown = masks
        .with_known(chat, &new)
        .whole(&format!("{SECRET} ghp_rotated987654321"));

    assert_eq!(shown, "*** ***");
    assert_eq!(masks.with_known(other, &new).whole(SECRET), SECRET);
}
