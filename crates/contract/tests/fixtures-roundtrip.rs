#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use markhor_contract::command::{CommandKind, fingerprint};
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::reply::ErrorReply;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[path = "fixture-tables/account-fixture-table.rs"]
mod account_table;
#[path = "fixture-tables/agent-cli-fixture-table.rs"]
mod agent_cli_table;
#[path = "fixture-tables/agent-mcp-fixture-table.rs"]
mod agent_mcp_table;
#[path = "fixture-tables/background-fixture-table.rs"]
mod background_table;
#[path = "fixture-tables/chat-group-fixture-table.rs"]
mod chat_group_table;
#[path = "fixture-tables/chat-settings-fixture-table.rs"]
mod chat_settings_table;
#[path = "fixture-tables/composer-fixture-table.rs"]
mod composer_table;
#[path = "fixture-tables/core-fixture-table.rs"]
mod core_table;
#[path = "fixture-tables/device-fixture-table.rs"]
mod device_table;
#[path = "fixture-tables/file-fixture-table.rs"]
mod file_table;
#[path = "fixture-tables/find-fixture-table.rs"]
mod find_table;
#[path = "fixture-tables/handoff-fixture-table.rs"]
mod handoff_table;
#[path = "fixture-tables/hub-fixture-table.rs"]
mod hub_table;
#[path = "fixture-tables/import-fixture-table.rs"]
mod import_table;
#[path = "fixture-tables/preview-fixture-table.rs"]
mod preview_table;
#[path = "fixture-tables/project-icon-fixture-table.rs"]
mod project_icon_table;
#[path = "fixture-tables/project-search-fixture-table.rs"]
mod project_search_table;
#[path = "fixture-tables/pull-request-fixture-table.rs"]
mod pull_request_table;
#[path = "fixture-tables/schedule-fixture-table.rs"]
mod schedule_table;
#[path = "fixture-tables/share-fixture-table.rs"]
mod share_table;
#[path = "fixture-tables/terminal-fixture-table.rs"]
mod terminal_table;
#[path = "fixture-tables/transfer-fixture-table.rs"]
mod transfer_table;
#[path = "fixture-tables/usage-fixture-table.rs"]
mod usage_table;
#[path = "fixture-tables/workspace-fixture-table.rs"]
mod workspace_table;
#[path = "fixture-tables/worktree-fixture-table.rs"]
mod worktree_table;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn read_fixture(name: &str) -> Value {
    let path = fixtures_dir().join(format!("{name}.json"));
    let text = fs::read_to_string(&path).unwrap();

    serde_json::from_str(&text).unwrap()
}

fn assert_round_trip<T: Serialize + DeserializeOwned>(name: &str) {
    let original = read_fixture(name);

    let parsed: T = serde_json::from_value(original.clone())
        .unwrap_or_else(|error| panic!("{name} does not parse: {error}"));

    assert_eq!(
        serde_json::to_value(&parsed).unwrap(),
        original,
        "{name} changed on round trip"
    );
}

type FixtureCheck = (&'static str, fn(&str));

const VECTORS: &[&str] = &["fingerprint-vector", "fingerprint-vector-unicode"];

fn typed() -> impl Iterator<Item = &'static FixtureCheck> {
    core_table::CORE_TYPED
        .iter()
        .chain(workspace_table::WORKSPACE_TYPED)
        .chain(chat_settings_table::CHAT_SETTINGS_TYPED)
        .chain(usage_table::USAGE_TYPED)
        .chain(hub_table::HUB_TYPED)
        .chain(composer_table::COMPOSER_TYPED)
        .chain(find_table::FIND_TYPED)
        .chain(import_table::IMPORT_TYPED)
        .chain(project_icon_table::PROJECT_ICON_TYPED)
        .chain(project_search_table::PROJECT_SEARCH_TYPED)
        .chain(pull_request_table::PULL_REQUEST_TYPED)
        .chain(file_table::FILE_TYPED)
        .chain(schedule_table::SCHEDULE_TYPED)
        .chain(chat_group_table::CHAT_GROUP_TYPED)
        .chain(terminal_table::TERMINAL_TYPED)
        .chain(agent_cli_table::AGENT_CLI_TYPED)
        .chain(preview_table::PREVIEW_TYPED)
        .chain(agent_mcp_table::AGENT_MCP_TYPED)
        .chain(share_table::SHARE_TYPED)
        .chain(handoff_table::HANDOFF_TYPED)
        .chain(account_table::ACCOUNT_TYPED)
        .chain(transfer_table::TRANSFER_TYPED)
        .chain(device_table::DEVICE_TYPED)
        .chain(worktree_table::WORKTREE_TYPED)
        .chain(background_table::BACKGROUND_TYPED)
}

#[test]
fn every_typed_fixture_round_trips() {
    for (name, check) in typed() {
        check(name);
    }
}

#[test]
fn every_event_fixture_round_trips() {
    for name in fixture_names()
        .iter()
        .filter(|name| name.starts_with("event-"))
    {
        assert_round_trip::<EventEnvelope>(name);
    }
}

#[test]
fn every_error_fixture_round_trips() {
    for name in fixture_names()
        .iter()
        .filter(|name| name.starts_with("reply-error-"))
    {
        assert_round_trip::<ErrorReply>(name);
    }
}

#[test]
fn every_fixture_file_is_checked() {
    let checked: BTreeSet<String> = typed()
        .map(|(name, _)| name.to_string())
        .chain(VECTORS.iter().map(|name| name.to_string()))
        .collect();

    let unchecked: Vec<String> = fixture_names()
        .into_iter()
        .filter(|name| !name.starts_with("event-") && !name.starts_with("reply-error-"))
        .filter(|name| !checked.contains(name))
        .collect();

    assert!(
        unchecked.is_empty(),
        "fixtures without a test: {unchecked:?}"
    );
}

#[test]
fn fingerprints_match_vectors() {
    for name in VECTORS {
        let vector = read_fixture(name);

        let conversation_id: ConversationId =
            serde_json::from_value(vector["conversation_id"].clone()).unwrap();

        let kind: CommandKind = serde_json::from_value(vector["kind"].clone()).unwrap();

        let run_id: Option<RunId> =
            serde_json::from_value(vector["expected_run_id"].clone()).unwrap();

        let actual = fingerprint(
            conversation_id,
            kind,
            vector["text"].as_str().unwrap(),
            vector["model"].as_str(),
            run_id,
        );

        assert_eq!(actual, vector["fingerprint"].as_str().unwrap(), "{name}");
    }
}

fn fixture_names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(fixtures_dir())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();

    names.sort();

    names
}
