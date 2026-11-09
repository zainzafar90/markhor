#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::agent_cli::AgentCliList;
use markhor_contract::attachment::CopyAttachment;
use markhor_contract::block::BlockPage;
use markhor_contract::chat_group::CreateChatGroup;
use markhor_contract::device::DeviceList;
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::model_list::ModelsReply;
use markhor_contract::project::ProjectReply;
use markhor_contract::reply::EnvironmentInfo;
use markhor_contract::schedule_plan::ScheduleTarget;
use markhor_contract::schedule_task::CreateScheduleTask;
use markhor_contract::session_import::SessionList;
use markhor_contract::session_scan::ImportCandidates;
use markhor_contract::todo_list::TodoListReply;
use markhor_contract::transfer::{PreviewTransfer, StartTransfer, TransferPreview};
use markhor_contract::transfer_inbox::BeginInbox;
use markhor_contract::transfer_steps::TargetFacts;
use markhor_contract::turn_diff::TurnList;
use serde::de::DeserializeOwned;

fn legacy<T: DeserializeOwned>(name: &str) -> T {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/legacy")
        .join(format!("{name}.json"));

    serde_json::from_str(&fs::read_to_string(path).unwrap())
        .unwrap_or_else(|error| panic!("{name} does not parse: {error}"))
}

#[test]
fn a_model_list_without_a_window_still_parses() {
    let reply: ModelsReply = legacy("reply-models-before-window");
    let models = reply.agents[0].models.as_ref().unwrap();

    assert_eq!(models[0].context_window, None);
    assert_eq!(models[0].accepts_images, None);
}

#[test]
fn a_to_do_list_without_an_explanation_still_parses() {
    let reply: TodoListReply = legacy("reply-todos-before-explanation");

    assert_eq!(reply.explanation, None);
    assert_eq!(reply.items.len(), 2);
}

#[test]
fn an_agent_list_without_update_facts_still_parses() {
    let list: AgentCliList = legacy("reply-agent-cli-list-before-update-check");

    assert!(list.agents.iter().all(|a| a.latest_version.is_none()));
    assert!(list.agents.iter().all(|a| a.update_available.is_none()));
}

#[test]
fn a_copy_request_without_a_destination_still_parses() {
    let body: CopyAttachment = legacy("attachment-copy-before-destination");

    assert_eq!(body.conversation_id, None);
}

#[test]
fn a_device_list_without_a_preview_switch_reads_as_preview_on() {
    let list: DeviceList = legacy("device-list-before-preview");

    assert!(list.devices.iter().all(|device| device.preview));
}

#[test]
fn a_turn_list_without_start_facts_still_parses() {
    let list: TurnList = legacy("reply-turn-list-before-start-saved");

    assert_eq!(list.turns.len(), 4);
    assert!(list.turns.iter().all(|turn| !turn.start_saved));
}

#[test]
fn a_run_started_without_an_agent_still_parses() {
    let envelope: EventEnvelope = legacy("event-run-started-before-agent");

    match envelope.event {
        Event::RunStarted {
            harness, acp_agent, ..
        } => {
            assert_eq!(harness, None);
            assert_eq!(acp_agent, None);
        }
        other => panic!("not run.started: {other:?}"),
    }
}

#[test]
fn import_candidates_without_accounts_still_parse() {
    let reply: ImportCandidates = legacy("reply-import-candidates-before-accounts");

    assert_eq!(reply.candidates.len(), 2);
    assert!(reply.candidates[0].accounts.is_empty());
}

#[test]
fn a_session_list_without_accounts_still_parses() {
    let list: SessionList = legacy("reply-session-list-before-account");

    assert_eq!(list.sessions.len(), 2);
    assert!(list.sessions.iter().all(|row| row.account.is_none()));
}

#[test]
fn a_requeue_without_a_refusal_reason_still_parses() {
    let envelope: EventEnvelope = legacy("event-command-requeued-before-reason");

    assert!(matches!(
        envelope.event,
        Event::CommandRequeued { reason: None, .. }
    ));
}

#[test]
fn an_active_run_without_its_command_still_parses() {
    let page: BlockPage = legacy("block-page-active-run-before-command");
    let run = page.active_run.unwrap();

    assert_eq!(run.command_id, None);
}

#[test]
fn an_acp_agent_without_capabilities_still_parses() {
    let info: EnvironmentInfo = legacy("environment-before-acp-capabilities");

    assert_eq!(info.acp_agents[0].capabilities, None);
}

#[test]
fn a_scheduled_new_chat_without_an_acp_agent_still_parses() {
    let body: CreateScheduleTask = legacy("schedule-task-create-before-acp-agent");

    match body.target {
        ScheduleTarget::NewChat { acp_agent, .. } => assert_eq!(acp_agent, None),
        other => panic!("not a new chat: {other:?}"),
    }
}

#[test]
fn a_group_without_acp_agents_still_parses() {
    let body: CreateChatGroup = legacy("chat-group-create-before-acp-agent");

    assert!(body.targets.iter().all(|target| target.acp_agent.is_none()));
}

#[test]
fn an_acp_agent_without_a_status_still_parses() {
    let info: EnvironmentInfo = legacy("environment-before-acp-status");

    assert_eq!(info.acp_agents[0].status, None);
}

#[test]
fn move_requests_without_an_account_still_parse_as_the_default() {
    let start: StartTransfer = legacy("transfer-start-before-account");
    let preview: PreviewTransfer = legacy("transfer-preview-before-account");
    let begin: BeginInbox = legacy("transfer-begin-before-account");

    assert_eq!(start.target_account, None);
    assert_eq!(preview.target_account, None);
    assert_eq!(begin.account, None);
}

#[test]
fn move_answers_without_accounts_still_parse_as_none() {
    let facts: TargetFacts = legacy("transfer-target-facts-before-accounts");
    let shown: TransferPreview = legacy("reply-transfer-preview-before-accounts");

    assert!(facts.accounts.is_empty());
    assert!(shown.target_accounts.is_empty());
}

#[test]
fn a_project_without_chat_defaults_still_parses() {
    let reply: ProjectReply = legacy("reply-project-before-defaults");

    assert_eq!(reply.project.default_acp_agent, None);
    assert_eq!(reply.project.default_account_id, None);
}
