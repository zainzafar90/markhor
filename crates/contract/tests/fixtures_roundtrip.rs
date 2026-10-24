#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use zenro_contract::block::{Block, BlockPage, ConversationList};
use zenro_contract::command::{CommandKind, SubmitCommand, fingerprint};
use zenro_contract::event::{EventEnvelope, ResyncRequired};
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::{AcceptedReply, EnvironmentInfo, ErrorReply};
use zenro_contract::search::SearchResults;
use zenro_contract::write::{
    ApprovalDecisionBody, ApprovalReply, ConversationCreatedReply, CreateConversation, OkReply,
    ResolveCommand,
};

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

const TYPED: &[FixtureCheck] = &[
    (
        "command-submit-queue-next",
        assert_round_trip::<SubmitCommand>,
    ),
    (
        "command-submit-interrupt",
        assert_round_trip::<SubmitCommand>,
    ),
    (
        "conversation-create",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-create-with-harness",
        assert_round_trip::<CreateConversation>,
    ),
    (
        "conversation-created-reply",
        assert_round_trip::<ConversationCreatedReply>,
    ),
    ("command-resolve", assert_round_trip::<ResolveCommand>),
    ("reply-ok", assert_round_trip::<OkReply>),
    ("reply-accepted", assert_round_trip::<AcceptedReply>),
    ("reply-replayed", assert_round_trip::<AcceptedReply>),
    (
        "reply-error-command-id-conflict",
        assert_round_trip::<ErrorReply>,
    ),
    (
        "reply-error-persistence-failed",
        assert_round_trip::<ErrorReply>,
    ),
    ("environment", assert_round_trip::<EnvironmentInfo>),
    ("conversation-list", assert_round_trip::<ConversationList>),
    ("block-page", assert_round_trip::<BlockPage>),
    ("block-approval", assert_round_trip::<Block>),
    ("block-user-recovered", assert_round_trip::<Block>),
    (
        "approval-decision",
        assert_round_trip::<ApprovalDecisionBody>,
    ),
    ("reply-approval", assert_round_trip::<ApprovalReply>),
    (
        "reply-error-approval-resolved",
        assert_round_trip::<ErrorReply>,
    ),
    ("search-results", assert_round_trip::<SearchResults>),
    (
        "stream-resync-required",
        assert_round_trip::<ResyncRequired>,
    ),
];

const VECTORS: &[&str] = &["fingerprint-vector", "fingerprint-vector-unicode"];

#[test]
fn every_typed_fixture_round_trips() {
    for (name, check) in TYPED {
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
fn every_fixture_file_is_checked() {
    let checked: BTreeSet<String> = TYPED
        .iter()
        .map(|(name, _)| name.to_string())
        .chain(VECTORS.iter().map(|name| name.to_string()))
        .collect();
    let unchecked: Vec<String> = fixture_names()
        .into_iter()
        .filter(|name| !name.starts_with("event-") && !checked.contains(name))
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

#[test]
fn submit_rejects_unknown_fields() {
    let mut body = read_fixture("command-submit-queue-next");
    body["settings_override"] = Value::Bool(true);

    assert!(serde_json::from_value::<SubmitCommand>(body).is_err());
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

#[test]
fn create_without_harness_field_means_server_default() {
    let mut body = read_fixture("conversation-create");
    body.as_object_mut().unwrap().remove("harness");

    let parsed: CreateConversation = serde_json::from_value(body).unwrap();

    assert_eq!(parsed.harness, None);
}

#[test]
fn unknown_harness_is_rejected() {
    let mut body = read_fixture("conversation-create-with-harness");
    body["harness"] = Value::String("pi".to_owned());

    assert!(serde_json::from_value::<CreateConversation>(body).is_err());
}
