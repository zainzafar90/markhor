#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::GroupId;
use serde_json::json;

use support::flow::{command_status, wait_status};
use support::groups::{Target, body, post_group};
use support::server::TestServer;
use support::workspace::{home, make_repo, open_project};

#[tokio::test]
async fn keeping_one_stops_the_turns_still_running_in_the_others() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("working").hang());
    adapter.push_script(Script::new().session().text("working").hang());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let targets = [Target::new("fake"), Target::new("fake")];
    let group = GroupId::new_v7();
    let reply = post_group(&client, &body(group, Some(project), "worktree", &targets)).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    for target in &targets {
        wait_status(&client, target.chat, target.command, CommandStatus::Running).await;
    }

    let kept = client
        .post(
            &format!("/v1/chat-groups/{group}/keep"),
            &json!({ "conversation_id": targets[0].chat }),
        )
        .await;

    assert_eq!(kept.status, 200, "{}", kept.body);
    wait_status(
        &client,
        targets[1].chat,
        targets[1].command,
        CommandStatus::Interrupted,
    )
    .await;
    assert_eq!(
        command_status(&client, targets[0].chat, targets[0].command).await,
        CommandStatus::Running,
        "the kept chat keeps working"
    );
    server.stop();
}
