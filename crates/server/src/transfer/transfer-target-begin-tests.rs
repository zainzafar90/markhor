#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::Adapter;
use zenro_contract::agent_controls::{PermissionMode, PlanMode};
use zenro_contract::chat_settings::Subagents;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, EnvironmentId, TransferId};
use zenro_contract::transfer::MoveCounts;
use zenro_contract::transfer_inbox::BeginInbox;
use zenro_contract::transfer_manifest::Locked;
use zenro_contract::transfer_steps::{ChatSettings, SourceFacts};

use super::validate_begin;
use crate::adapter_select::Adapters;
use crate::transfer::ids::target_chat_id;

fn adapters() -> Adapters {
    let fake: Arc<dyn Adapter> = FakeAdapter::new(Barriers::new());

    Adapters::new(vec![(Harness::Fake, fake)]).unwrap()
}

fn begin(tid: TransferId, model: &str, effort: &str) -> BeginInbox {
    BeginInbox {
        conversation_id: target_chat_id(tid),
        source_name: "vps".to_owned(),
        source_conversation_id: ConversationId::new_v7(),
        locked: Locked {
            facts: SourceFacts {
                environment_id: EnvironmentId::new_v7(),
                conversation_id: ConversationId::new_v7(),
                title: "t".to_owned(),
                harness: Harness::Fake,
                acp_agent: None,
                settings: ChatSettings {
                    model: model.to_owned(),
                    effort: effort.to_owned(),
                    permission_mode: PermissionMode::Ask,
                    plan: PlanMode::Off,
                    subagents: Subagents::On,
                },
                moves: MoveCounts {
                    blocks: 0,
                    turns: 0,
                    bookmarks: 0,
                    queued: 0,
                    attachments: 0,
                    attachment_bytes: 0,
                },
                folder: None,
                refusals: Vec::new(),
            },
            pinned: false,
            snooze: None,
            bookmarks: Vec::new(),
            todos: Vec::new(),
            queued: Vec::new(),
            attachments: Vec::new(),
        },
    }
}

#[test]
fn a_manifest_for_this_moves_derived_chat_with_plain_settings_is_accepted() {
    let tid = TransferId::new_v7();

    assert!(validate_begin(&adapters(), tid, &begin(tid, "opus", "high")).is_ok());
}

#[test]
fn a_hostile_model_or_effort_or_a_chat_id_the_sender_chose_is_refused() {
    let tid = TransferId::new_v7();
    let mut foreign = begin(tid, "opus", "high");

    foreign.conversation_id = ConversationId::new_v7();

    assert!(validate_begin(&adapters(), tid, &foreign).is_err());
    assert!(validate_begin(&adapters(), tid, &begin(tid, "a b; rm -rf /", "high")).is_err());
    assert!(validate_begin(&adapters(), tid, &begin(tid, "opus", "turbo; x")).is_err());
}

#[test]
fn an_agent_that_is_not_enabled_here_is_refused() {
    let tid = TransferId::new_v7();
    let mut codex = begin(tid, "opus", "high");

    codex.locked.facts.harness = Harness::Codex;

    assert!(validate_begin(&adapters(), tid, &codex).is_err());
}
