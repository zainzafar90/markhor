#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_facts::PrPart;
use markhor_contract::pull_request_write::PrWriteReply;
use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

const RUNS: &str = "https://github.com/zain/site/actions/runs";

fn run(name: &str, conclusion: &str, id: u64) -> Value {
    json!({
        "__typename": "CheckRun", "name": name, "status": "COMPLETED",
        "conclusion": conclusion, "detailsUrl": format!("{RUNS}/{id}/job/7"),
        "startedAt": "2026-10-26T09:00:00Z", "completedAt": "2026-10-26T09:01:31Z",
        "isRequired": true,
    })
}

fn status(name: &str, state: &str) -> Value {
    json!({
        "__typename": "StatusContext", "context": name, "state": state,
        "targetUrl": "https://ci.example.com/build/1", "isRequired": false,
    })
}

fn seed_checks(world: &PrWorld, nodes: &[Value]) {
    let pull = json!({
        "headRefOid": HEAD, "viewerDidAuthor": true, "viewerLatestReviewRequest": null,
        "commits": { "nodes": [{ "commit": { "statusCheckRollup": {
            "contexts": { "totalCount": nodes.len(), "nodes": nodes }
        } } }] },
    });

    world.write(
        "graphql-checks.json",
        &json!({ "data": { "repository": { "pullRequest": pull } } }).to_string(),
    );
}

async fn rerun(world: &PrWorld) -> support::client::HttpReply {
    world
        .send_write(&write_body(12, HEAD, json!({ "kind": "rerun" })))
        .await
}

#[tokio::test]
async fn rerun_asks_gh_for_each_failing_actions_run_once_and_skips_the_rest() {
    let world = PrWorld::start().await;

    world.seed(12);
    seed_checks(
        &world,
        &[
            run("unit", "FAILURE", 9001),
            run("lint", "FAILURE", 9001),
            run("e2e", "FAILURE", 9002),
            run("build", "SUCCESS", 9003),
            status("ci/other", "FAILURE"),
        ],
    );

    let reply = rerun(&world).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec![
            "gh run rerun 9001 --failed --repo zain/site",
            "gh run rerun 9002 --failed --repo zain/site"
        ]
    );

    let done: PrWriteReply = reply.json();

    assert_eq!(done.changed, vec![PrPart::Checks]);
}

#[tokio::test]
async fn rerun_refuses_when_only_other_ci_systems_are_failing() {
    let world = PrWorld::start().await;

    world.seed(12);
    seed_checks(
        &world,
        &[status("ci/other", "FAILURE"), run("unit", "SUCCESS", 9001)],
    );

    let reply = rerun(&world).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn a_run_link_on_another_host_is_never_handed_to_gh() {
    let world = PrWorld::start().await;

    world.seed(12);

    let mut foreign = run("unit", "FAILURE", 9001);

    foreign["detailsUrl"] = json!("https://evil.example.com/zain/site/actions/runs/9001");
    seed_checks(&world, &[foreign]);

    let reply = rerun(&world).await;

    assert_eq!(reply.status, 400, "{}", reply.body);
    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn rerun_announces_only_the_checks_part() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = rerun(&world).await;
    let events = support::flow::journal(&world.world.binary.client).await;
    let parts: Vec<_> = events
        .iter()
        .filter_map(|event| match &event.event {
            markhor_contract::event::Event::PrUpdated(each) => Some(each.parts.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(parts, vec![vec![PrPart::Checks]]);
}
