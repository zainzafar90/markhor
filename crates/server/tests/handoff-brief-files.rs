#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;

use support::checkpoint::{Rig, turn};
use support::handoff::{pick, preview};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn the_brief_names_changed_files_with_counts_and_the_branch_state() {
    let dir = tempfile::tempdir().unwrap();
    let fake = FakeAdapter::new(Barriers::new());
    let codex = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(
        dir.path(),
        vec![(Harness::Fake, fake.clone()), (Harness::Codex, codex)],
    );
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, reply) = new_chat(&client, project, "in_folder").await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let rig = Rig {
        barriers: fake.barriers(),
        adapter: fake,
        client,
        server,
        repo,
        project,
        chat,
    };

    turn(&rig, |repo| {
        std::fs::write(repo.join("notes.txt"), "a\nb\n").unwrap();
    })
    .await;
    assert_eq!(pick(&rig.client, chat, "codex").await.status, 200);

    let shown = preview(&rig.client, chat).await;
    let brief = shown["brief"]["text"].as_str().unwrap();

    assert!(
        brief.contains("Files changed:\n- notes.txt (+2 -0)"),
        "{brief}"
    );
    assert!(
        brief.contains("Git: on branch main, 1 uncommitted file."),
        "{brief}"
    );
    rig.server.stop();
}
