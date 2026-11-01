use markhor_contract::ids::ConversationId;
use markhor_contract::worktree_base::BaseList;
use markhor_contract::write::ConversationMode;

use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::NewChatChoices;
use crate::newchat::newchat_choices::{branch_list, clean_base, clean_model};
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{accepted, created, rig, settle};
use crate::wire::wire_request::Reply;
use crate::wire::wire_stub::{gone, ok};

const BASES: &str = include_str!("../../../contract/fixtures/worktree-bases.json");
const PROJECT: &str = "01920000-0000-7000-8000-000000000001";

fn input(model: Option<&str>, base: Option<&str>) -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new())
        .unwrap()
        .with_choices(NewChatChoices {
            model: model.map(str::to_owned),
            base_branch: base.map(str::to_owned),
        })
        .unwrap()
}

fn refused(status: u16, code: &str) -> Result<Reply, String> {
    Ok(Reply {
        status,
        body: format!(r#"{{"error":"{code}","message":"no"}}"#),
        retry_after_ms: None,
    })
}

#[test]
fn no_choice_leaves_the_request_as_it_was() {
    let body = input(None, None).body(ConversationId::new_v7());

    assert_eq!(body.mode, None);
    assert_eq!(body.base, None);

    let json = serde_json::to_value(&body).unwrap();

    assert!(json.get("base").is_none());
}

#[test]
fn a_branch_starts_a_worktree_from_it() {
    let body = input(None, Some("release/1.2")).body(ConversationId::new_v7());

    assert_eq!(body.mode, Some(ConversationMode::Worktree));
    assert_eq!(body.base.as_deref(), Some("release/1.2"));
}

#[test]
fn a_model_named_default_means_no_choice() {
    assert_eq!(clean_model(Some("default".into())).unwrap(), None);
    assert_eq!(clean_model(Some("  ".into())).unwrap(), None);
    assert_eq!(clean_model(None).unwrap(), None);
    assert_eq!(
        clean_model(Some("claude-opus-5-5".into()))
            .unwrap()
            .as_deref(),
        Some("claude-opus-5-5")
    );
}

#[test]
fn a_model_or_branch_that_could_be_a_flag_is_refused() {
    assert!(clean_model(Some("-rf".into())).is_err());
    assert!(clean_model(Some("a b".into())).is_err());
    assert!(clean_model(Some("x".repeat(300))).is_err());
    assert!(clean_base(Some("--force".into())).is_err());
    assert!(clean_base(Some("a b".into())).is_err());
    assert!(clean_base(Some("a\0b".into())).is_err());
    assert_eq!(clean_base(Some(" ".into())).unwrap(), None);
}

#[test]
fn different_choices_are_different_requests() {
    let plain = input(None, None).key("p");

    assert_ne!(plain, input(Some("claude-opus-5-5"), None).key("p"));
    assert_ne!(plain, input(None, Some("main")).key("p"));
    assert_eq!(plain, input(None, None).key("p"));
}

#[test]
fn branches_keep_the_servers_order_and_flags() {
    let list: BaseList = serde_json::from_str(BASES).unwrap();
    let shown = branch_list(&list);

    assert_eq!(shown.current.as_deref(), Some("main"));
    assert_eq!(shown.branches.len(), 2);
    assert!(shown.branches[0].is_current && !shown.branches[0].is_remote);
    assert!(shown.branches[1].is_remote);
}

#[tokio::test(start_paused = true)]
async fn the_chosen_model_rides_on_the_first_message_and_the_branch_on_the_create() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });

    rig.session
        .create_chat(input(Some("claude-opus-5-5"), Some("release/1.2")))
        .await
        .unwrap();
    settle().await;

    let creates = rig.creates();
    let commands = rig.commands();

    assert_eq!(creates[0]["mode"], "worktree");
    assert_eq!(creates[0]["base"], "release/1.2");
    assert_eq!(commands[0]["settings"]["model"], "claude-opus-5-5");
}

#[tokio::test(start_paused = true)]
async fn a_project_without_git_has_no_branch_list() {
    let rig = rig(|_, _| refused(409, "not_a_git_repo"));
    let shown = rig.session.new_chat_branches(PROJECT.into()).await;

    assert_eq!(shown.unwrap(), None);
}

#[tokio::test(start_paused = true)]
async fn a_server_without_the_route_has_no_branch_list() {
    let rig = rig(|_, _| refused(404, "not_found"));
    let shown = rig.session.new_chat_branches(PROJECT.into()).await;

    assert_eq!(shown.unwrap(), None);
}

#[tokio::test(start_paused = true)]
async fn a_dead_network_is_an_error_not_an_empty_list() {
    let rig = rig(|_, _| gone(500));
    let shown = rig.session.new_chat_branches(PROJECT.into()).await;

    assert!(shown.is_err());
}

#[tokio::test(start_paused = true)]
async fn the_server_branch_list_is_shown() {
    let rig = rig(|_, _| ok(BASES));
    let shown = rig
        .session
        .new_chat_branches(PROJECT.into())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(shown.current.as_deref(), Some("main"));
}

#[tokio::test(start_paused = true)]
async fn the_model_list_follows_the_agent() {
    let rig = rig(|request, _| {
        assert!(request.path.contains("harness=codex"));

        ok(include_str!("../../../contract/fixtures/reply-models.json"))
    });
    let shown = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert_eq!(shown.agent, AgentKind::Codex);
}
