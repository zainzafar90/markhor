#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, EnvironmentId, TransferId};
use markhor_contract::transfer::MoveCounts;
use markhor_contract::transfer_inbox::BeginInbox;
use markhor_contract::transfer_manifest::Locked;
use markhor_contract::transfer_steps::{
    ChatSettings, FolderFacts, MAX_PATCH_BYTES, MAX_PATCH_FILES, SourceFacts,
};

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
        account: None,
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

fn with_patch(tid: TransferId, bytes: u64, files: u64) -> BeginInbox {
    let mut moved = begin(tid, "opus", "high");

    moved.locked.facts.folder = Some(FolderFacts {
        project_name: "site".to_owned(),
        remote_url: "https://example.com/a/b".to_owned(),
        branch: "main".to_owned(),
        head_commit: "a".repeat(40),
        base_branch: "main".to_owned(),
        base_commit: "a".repeat(40),
        uncommitted_files: files,
        patch_bytes: bytes,
        patch_sha256: None,
    });

    moved
}

#[test]
fn a_patch_over_the_size_or_file_limit_is_refused_by_the_receiver() {
    let tid = TransferId::new_v7();
    let fits = with_patch(tid, MAX_PATCH_BYTES, MAX_PATCH_FILES);

    assert!(validate_begin(&adapters(), tid, &fits).is_ok());

    for big in [
        with_patch(tid, MAX_PATCH_BYTES + 1, 1),
        with_patch(tid, 1, MAX_PATCH_FILES + 1),
    ] {
        assert!(validate_begin(&adapters(), tid, &big).is_err());
    }
}

#[test]
fn a_hash_that_is_not_a_sha256_is_refused_by_the_receiver() {
    let tid = TransferId::new_v7();
    let mut sealed = with_patch(tid, 10, 1);

    sealed.locked.facts.folder.as_mut().unwrap().patch_sha256 = Some("a".repeat(64));

    assert!(validate_begin(&adapters(), tid, &sealed).is_ok());

    sealed.locked.facts.folder.as_mut().unwrap().patch_sha256 = Some("../x".to_owned());

    assert!(validate_begin(&adapters(), tid, &sealed).is_err());
}
