use crate::newchat::newchat_choices_kit::refused;
use crate::newchat::newchat_kit::rig;
use crate::wire::wire_stub::{gone, ok};

const BASES: &str = include_str!("../../../contract/fixtures/worktree-bases.json");
const NEW_CHATS: &str = include_str!("../../../contract/fixtures/worktree-new-chats.json");

const PROJECT: &str = "01920000-0000-7000-8000-000000000001";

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
