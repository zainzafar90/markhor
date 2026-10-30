#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::flow::{journal, of_type};
use support::git_actions::{GhWorld, git_post, serve_with_gh};
use support::git_world::folder_of;
use support::workspace::{error_code, git, worktree_chat, worktrees};

async fn prepared(world: &GhWorld) -> ConversationId {
    let (chat, created) = worktree_chat(&world.binary.client, world.project).await;

    std::fs::write(folder_of(&created).join("feature.txt"), "feature\n").unwrap();

    for action in ["commit", "push"] {
        let reply = git_post(&world.binary.client, chat, action, &json!({})).await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    chat
}

#[tokio::test]
async fn standalone_pr_records_created_and_existing_pr_facts() {
    for existing in [false, true] {
        let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let world = serve_with_gh(data.path(), root.path()).await;
        let chat = prepared(&world).await;
        let client = &world.binary.client;

        if existing {
            world.gh.set_pr(r#"{"number":7,"url":"https://github.com/zain/site/pull/7","state":"OPEN","isDraft":false}"#);
        }

        let reply = git_post(client, chat, "pr", &json!({})).await;

        assert_eq!(reply.status, 200, "{}", reply.body);
        assert_eq!(reply.value()["done"], !existing);

        let listed = worktrees(client, world.project).await;
        let row = &listed["worktrees"][0];

        assert_eq!(row["pr_number"], 7);
        assert_eq!(row["pr_url"], "https://github.com/zain/site/pull/7");
        assert_eq!(
            of_type(&journal(client).await, "worktree.published").len(),
            1
        );

        let again = git_post(client, chat, "pr", &json!({})).await;

        assert_eq!(again.status, 200, "{}", again.body);
        assert_eq!(
            of_type(&journal(client).await, "worktree.published").len(),
            1
        );
    }
}

#[tokio::test]
async fn both_pr_paths_refuse_a_missing_recorded_base_before_creating_a_pr() {
    for (publish, existing) in [(false, false), (false, true), (true, false), (true, true)] {
        let (data, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let world = serve_with_gh(data.path(), root.path()).await;

        git(&world.repo, &["branch", "feature-base"]);

        let chat = ConversationId::new_v7();
        let client = &world.binary.client;
        let created = client
            .post(
                "/v1/conversations",
                &json!({
                    "conversation_id": chat,
                    "project_id": world.project,
                    "mode": "worktree",
                    "base": "feature-base",
                }),
            )
            .await;

        assert_eq!(created.status, 201, "{}", created.body);
        std::fs::write(folder_of(&created.value()).join("feature.txt"), "feature\n").unwrap();

        for action in ["commit", "push"] {
            let reply = git_post(client, chat, action, &json!({})).await;

            assert_eq!(reply.status, 200, "{}", reply.body);
        }

        git(&world.repo, &["branch", "-D", "feature-base"]);

        if existing {
            world.gh.set_pr(r#"{"number":7,"url":"https://github.com/zain/site/pull/7","state":"OPEN","isDraft":false}"#);
        }

        let reply = if publish {
            client
                .post(&format!("/v1/conversations/{chat}/publish"), &json!({}))
                .await
        } else {
            git_post(client, chat, "pr", &json!({})).await
        };

        if !publish && existing {
            assert_eq!(reply.status, 200, "{}", reply.body);
            assert_eq!(reply.value()["done"], false);
            let listed = worktrees(client, world.project).await;

            assert_eq!(listed["worktrees"][0]["pr_number"], 7);
            assert!(!world.gh.calls().contains("pr create"));

            continue;
        }

        assert_eq!(error_code(&reply), "invalid", "{}", reply.body);
        assert!(
            reply.value()["message"]
                .as_str()
                .unwrap()
                .contains("feature-base")
        );
        assert!(
            !world.gh.calls().contains("pr create"),
            "{}",
            world.gh.calls()
        );
    }
}
