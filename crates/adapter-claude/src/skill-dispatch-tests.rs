#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use serde_json::{Value, json};

use crate::skill_dispatch::{SkillSplit, find_skill_split, skill_on_disk};
use crate::turn_input::prompt_content;

fn known(name: &str) -> bool {
    matches!(name, "review" | "ship" | "plugin:deep")
}

fn split(text: &str) -> Option<SkillSplit> {
    find_skill_split(text, known)
}

#[test]
fn text_before_a_skill_moves_to_a_leading_block() {
    let found = split("fix the login then /review the diff").unwrap();

    assert_eq!(found.leading, "fix the login then");
    assert_eq!(found.command, "/review the diff");
}

#[test]
fn only_the_last_skill_is_dispatched() {
    let found = split("do /review and then /ship now").unwrap();

    assert_eq!(found.leading, "do /review and then");
    assert_eq!(found.command, "/ship now");
}

#[test]
fn a_prompt_that_opens_with_a_slash_is_left_alone() {
    assert!(split("/review this").is_none());
    assert!(split("/compact keep /review").is_none());
}

#[test]
fn only_known_skills_in_token_position_split() {
    assert!(split("see /usr and /review/x and a/review").is_none());
    assert!(split("budget /5k then /2024").is_none());
}

#[test]
fn a_plugin_skill_name_with_a_colon_splits() {
    let found = split("go /plugin:deep").unwrap();

    assert_eq!(found.command, "/plugin:deep");
}

#[test]
fn a_skill_is_found_on_disk_by_folder_name_only() {
    let dir = tempfile::tempdir().unwrap();
    let skills = dir.path().join("skills");

    fs::create_dir_all(skills.join("review")).unwrap();
    fs::write(skills.join("review").join("SKILL.md"), "x").unwrap();

    let roots = [skills];

    assert!(skill_on_disk(&roots, "review"));
    assert!(!skill_on_disk(&roots, "missing"));
    assert!(!skill_on_disk(&roots, "../review"));
}

fn request(text: &str) -> TurnRequest {
    let dir = tempfile::tempdir().unwrap();
    let skill = dir.path().join(".claude/skills/review");

    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "x").unwrap();

    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: dir.keep().to_string_lossy().into_owned(),
        text: text.to_owned(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: false,
        cut: None,
        spawn: TurnSpawn::default(),
    }
}

#[test]
fn a_mid_message_skill_is_sent_as_two_text_blocks() {
    let content = prompt_content(&request("look at auth /review it"), None).unwrap();

    assert_eq!(
        content,
        json!([
            { "type": "text", "text": "look at auth" },
            { "type": "text", "text": "/review it" },
        ])
    );
}

#[test]
fn an_ordinary_prompt_stays_one_string() {
    let content = prompt_content(&request("look at auth /usr it"), None).unwrap();

    assert_eq!(content, Value::String("look at auth /usr it".into()));
}
