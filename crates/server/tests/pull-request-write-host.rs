#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld, view_json};

fn seed(world: &PrWorld, state: &str) {
    world.seed(12);
    world.write(
        "view-12.json",
        &view_json(12, HEAD).replace("\"OPEN\"", &format!("\"{state}\"")),
    );
}

async fn send(world: &PrWorld, kind: &str) -> support::client::HttpReply {
    world
        .send_write(&write_body(12, HEAD, json!({ "kind": kind })))
        .await
}

#[tokio::test]
async fn update_branch_puts_the_seen_head_and_only_on_an_open_pull_request() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");

    let reply = send(&world, "update_branch").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/pulls/12/update-branch --method PUT --input -"]
    );
    assert_eq!(
        world.stdin(1),
        json!({ "expected_head_sha": HEAD }).to_string()
    );

    seed(&world, "MERGED");

    assert_eq!(send(&world, "update_branch").await.status, 400);
    assert_eq!(world.writes().len(), 1);
}

#[tokio::test]
async fn delete_branch_removes_only_a_merged_same_repo_branch_at_the_merged_head() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    assert_eq!(send(&world, "delete_branch").await.status, 400);

    seed(&world, "MERGED");
    world.write("pr-meta.txt", "zain/site main\n");
    world.write("ref-sha.txt", &format!("{HEAD}\n"));

    let reply = send(&world, "delete_branch").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes().last().unwrap(),
        "gh api repos/zain/site/git/refs/heads/feature --method DELETE"
    );
}

#[tokio::test]
async fn delete_branch_refuses_forks_moved_branches_and_the_default_branch() {
    let world = PrWorld::start().await;

    seed(&world, "MERGED");
    world.write("ref-sha.txt", &format!("{HEAD}\n"));

    for (meta, sha) in [
        ("someone/site main", HEAD),
        ("zain/site feature", HEAD),
        ("zain/site main", "4a0d3b82c1e95f6b07d2f8e3c5b9a1d46e7f2b03"),
    ] {
        world.write("pr-meta.txt", &format!("{meta}\n"));
        world.write("ref-sha.txt", &format!("{sha}\n"));

        assert_eq!(
            send(&world, "delete_branch").await.status,
            400,
            "{meta} {sha}"
        );
    }

    assert!(!world.writes().iter().any(|line| line.contains("DELETE")));
}

#[tokio::test]
async fn revert_asks_the_host_for_a_revert_of_a_merged_pull_request_only() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    assert_eq!(send(&world, "revert").await.status, 400);

    seed(&world, "MERGED");

    let reply = send(&world, "revert").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(world.stdin(2).contains("revertPullRequest"));
    assert!(world.stdin(2).contains("NODE_12"));
}

#[tokio::test]
async fn approve_workflows_approves_each_waiting_fork_run_once() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    world.write("waiting-runs.txt", "");
    assert_eq!(send(&world, "approve_workflows").await.status, 400);

    world.write("waiting-runs.txt", "501\n502\n");

    let reply = send(&world, "approve_workflows").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(world.writes().ends_with(&[
        "gh api repos/zain/site/actions/runs/501/approve --method POST".to_owned(),
        "gh api repos/zain/site/actions/runs/502/approve --method POST".to_owned(),
    ]));
}

#[tokio::test]
async fn approval_reads_the_head_fork_and_refuses_a_deleted_one() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    world.write("waiting-runs.txt", "501\n");
    world.write("head-repo.txt", "\n");
    assert_eq!(send(&world, "approve_workflows").await.status, 400);
    assert!(!world.writes().iter().any(|line| line.contains("/approve")));

    world.write("head-repo.txt", "fork/site\n");
    assert_eq!(send(&world, "approve_workflows").await.status, 200);
    assert!(
        world.writes().contains(
            &"gh api repos/zain/site/pulls/12 --jq .head.repo.full_name // \"\"".to_owned()
        )
    );
}

#[tokio::test]
async fn a_failed_approval_reports_how_many_started() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    world.write("waiting-runs.txt", "501\n");
    world.write("fail-write-approve", "HTTP 403: Forbidden\n");

    let reply = send(&world, "approve_workflows").await;

    assert_ne!(reply.status, 200, "{}", reply.body);
}

#[tokio::test]
async fn a_partial_approval_still_announces_the_checks_part() {
    let world = PrWorld::start().await;

    seed(&world, "OPEN");
    world.write("waiting-runs.txt", "501\n502\n");
    world.write("fail-write-nth-4", "HTTP 403: Forbidden\n");

    let reply = send(&world, "approve_workflows").await;
    let events = support::flow::journal(&world.world.binary.client).await;
    let announced = events.iter().any(|event| {
        matches!(&event.event, markhor_contract::event::Event::PrUpdated(each)
            if each.parts == vec![markhor_contract::pull_request_facts::PrPart::Checks])
    });

    assert_ne!(reply.status, 200, "{}", reply.body);
    assert!(announced, "no pr.updated after the partial approval");
}

#[tokio::test]
async fn a_moved_head_stops_every_host_action_before_any_write() {
    let world = PrWorld::start().await;

    seed(&world, "MERGED");

    for kind in [
        "update_branch",
        "delete_branch",
        "revert",
        "approve_workflows",
    ] {
        let reply = world
            .send_write(&write_body(
                12,
                "4a0d3b82c1e95f6b07d2f8e3c5b9a1d46e7f2b03",
                json!({ "kind": kind }),
            ))
            .await;

        assert_eq!(reply.status, 409, "{kind}: {}", reply.body);
    }

    assert!(world.writes().is_empty());
}
