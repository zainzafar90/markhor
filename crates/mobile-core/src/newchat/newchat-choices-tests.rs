use markhor_contract::ids::ConversationId;
use markhor_contract::worktree_base::BaseList;
use markhor_contract::write::ConversationMode;

use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::NewChatChoices;
use crate::newchat::newchat_choices::{branch_list, clean_base, clean_model};
use crate::newchat::newchat_create::NewChat;
use crate::newchat::newchat_kit::{accepted, created, down, rig, settle};
use crate::wire::wire_request::Reply;
use crate::wire::wire_stub::{gone, ok};

const BASES: &str = include_str!("../../../contract/fixtures/worktree-bases.json");
const NEW_CHATS: &str = include_str!("../../../contract/fixtures/worktree-new-chats.json");
const SETTINGS: &str = include_str!("../../../contract/fixtures/reply-chat-settings.json");
const FELL_BACK: &str =
    include_str!("../../../contract/fixtures/conversation-created-reply-base-fetch.json");
const PROJECT: &str = "01920000-0000-7000-8000-000000000001";

fn input(model: Option<&str>, base: Option<&str>) -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new())
        .unwrap()
        .with_choices(NewChatChoices {
            model: model.map(str::to_owned),
            base_branch: base.map(str::to_owned),
            ticket: None,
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
    let shown = branch_list(&list, None);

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
    let rig = rig(|request, _| match request.path.ends_with("/bases") {
        true => ok(BASES),
        false => refused(404, "not_found"),
    });
    let shown = rig
        .session
        .new_chat_branches(PROJECT.into())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(shown.current.as_deref(), Some("main"));
    assert_eq!(shown.starts_from.as_deref(), Some("main"));
}

#[tokio::test(start_paused = true)]
async fn a_project_default_is_what_an_untouched_chat_starts_from() {
    let rig = rig(|request, _| match request.path.ends_with("/bases") {
        true => ok(BASES),
        false => ok(&NEW_CHATS.replace("\"main\"", "\"release/1.2\"")),
    });
    let shown = rig
        .session
        .new_chat_branches(PROJECT.into())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(shown.current.as_deref(), Some("main"));
    assert_eq!(shown.starts_from.as_deref(), Some("release/1.2"));
}

#[tokio::test(start_paused = true)]
async fn a_folder_default_starts_from_the_checked_out_branch() {
    let rig = rig(|request, _| match request.path.ends_with("/bases") {
        true => ok(BASES),
        false => ok(&NEW_CHATS.replace("worktree", "in_folder")),
    });
    let shown = rig
        .session
        .new_chat_branches(PROJECT.into())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(shown.starts_from, shown.current);
}

#[tokio::test(start_paused = true)]
async fn the_chosen_model_stays_the_chats_default() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return ok(SETTINGS);
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });

    rig.session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await
        .unwrap();
    settle().await;

    let pinned = rig.bodies("/settings");

    assert_eq!(pinned.len(), 1);
    assert_eq!(pinned[0]["default_model"], "claude-opus-5-5");
}

#[tokio::test(start_paused = true)]
async fn no_chosen_model_changes_no_settings() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });

    rig.session.create_chat(input(None, None)).await.unwrap();
    settle().await;

    assert!(rig.bodies("/settings").is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_failed_model_change_still_starts_the_chat() {
    let rig = rig(|request, _| {
        if request.path.ends_with("/settings") {
            return down();
        }

        match request.path.ends_with("/commands") {
            true => accepted(),
            false => created(),
        }
    });
    let chat = rig
        .session
        .create_chat(input(Some("claude-opus-5-5"), None))
        .await;

    settle().await;

    assert!(chat.is_ok());
    assert_eq!(rig.commands().len(), 1);
    assert_eq!(rig.bodies("/settings").len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_fetch_is_told_once() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => ok(FELL_BACK),
    });
    let chat = rig
        .session
        .create_chat(input(None, Some("release/1.2")))
        .await
        .unwrap();

    assert_eq!(
        rig.session.take_base_note(&chat).as_deref(),
        Some("could not reach origin; used the local copy")
    );
    assert_eq!(rig.session.take_base_note(&chat), None);
}

#[tokio::test(start_paused = true)]
async fn a_replaced_pairing_refuses_the_chat() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let held = NewChat {
        ticket: Some("an older pairing".into()),
        ..input(None, None)
    };

    assert!(rig.session.create_chat(held).await.is_err());
    assert!(rig.creates().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_current_pairing_starts_the_chat() {
    let rig = rig(|request, _| match request.path.ends_with("/commands") {
        true => accepted(),
        false => created(),
    });
    let ticket = rig.session.saved_pairing().map(|each| each.credential_id);
    let held = NewChat {
        ticket,
        ..input(None, None)
    };

    assert!(rig.session.create_chat(held).await.is_ok());
}

const MODELS: &str = include_str!("../../../contract/fixtures/reply-models.json");
const UNKNOWN: &str = r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","agents":[
    {"harness":"codex","source":null,"fetched_at":null,"models":null,"problem":"no list"}]}"#;

#[tokio::test(start_paused = true)]
async fn a_model_list_is_kept_for_next_time() {
    let rig = rig(|_, _| ok(MODELS));

    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Codex), None);

    let fetched = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert!(!fetched.models.is_empty());
    assert_eq!(
        rig.session.saved_new_chat_models(AgentKind::Codex),
        Some(fetched)
    );
}

#[tokio::test(start_paused = true)]
async fn a_list_that_comes_back_empty_keeps_the_saved_one() {
    let rig = rig(|_, count| ok(if count <= 1 { MODELS } else { UNKNOWN }));
    let first = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();
    let second = rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    assert_eq!(second.models, first.models);
    assert_eq!(
        rig.session.saved_new_chat_models(AgentKind::Codex),
        Some(first)
    );
}

#[tokio::test(start_paused = true)]
async fn one_agents_list_leaves_anothers_alone() {
    let rig = rig(|request, _| {
        ok(&MODELS.replace(
            "\"codex\"",
            if request.path.contains("claude") {
                "\"claude\""
            } else {
                "\"codex\""
            },
        ))
    });

    rig.session.new_chat_models(AgentKind::Codex).await.unwrap();
    rig.session
        .new_chat_models(AgentKind::Claude)
        .await
        .unwrap();

    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Codex)
            .is_some()
    );
    assert!(
        rig.session
            .saved_new_chat_models(AgentKind::Claude)
            .is_some()
    );
}

#[tokio::test(start_paused = true)]
async fn a_wipe_forgets_the_saved_lists() {
    let rig = rig(|_, _| ok(MODELS));

    rig.session.new_chat_models(AgentKind::Codex).await.unwrap();

    let epoch = rig.session.lock().epoch;

    rig.session.wipe_caches(epoch).unwrap();

    assert_eq!(rig.session.saved_new_chat_models(AgentKind::Codex), None);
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
