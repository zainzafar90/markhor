use markhor_contract::ids::ProjectId;
use serde_json::{Value, json};

use crate::support::client::{Client, HttpReply};
use crate::support::flow::journal;
use crate::support::git_actions::{FakeGh, GhWorld, serve_with_env, serve_with_gh};

pub const HEAD: &str = "3f9c2a71b0d84e5a96c1e7d2b4a8f0c35d6e1a92";
pub const NEXT_HEAD: &str = "4a0d3b82c1e95f6b07d2f8e3c5b9a1d46e7f2b03";

pub struct PrWorld {
    pub world: GhWorld,
    pub dirs: (tempfile::TempDir, tempfile::TempDir),
}

impl PrWorld {
    pub async fn start() -> Self {
        let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let world = serve_with_gh(dirs.0.path(), dirs.1.path()).await;

        Self { world, dirs }
    }

    pub async fn start_with_env(extra: &[(&str, &std::path::Path)]) -> Self {
        let dirs = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let config = "[user]\n\tname = Markhor Test\n\temail = test@markhor.invalid\n";
        let world = serve_with_env(dirs.0.path(), dirs.1.path(), config, extra).await;

        Self { world, dirs }
    }

    pub fn gh(&self) -> &FakeGh {
        &self.world.gh
    }

    pub fn project(&self) -> ProjectId {
        self.world.project
    }

    pub async fn get(&self, tail: &str) -> HttpReply {
        let path = format!("/v1/projects/{}/prs{tail}", self.project());

        self.world.binary.client.get(&path).await
    }

    pub async fn get_patient(&self, tail: &str) -> HttpReply {
        let path = format!("/v1/projects/{}/prs{tail}", self.project());

        self.world.binary.client.get_patient(&path).await
    }

    pub fn write(&self, name: &str, text: &str) {
        std::fs::write(self.gh().state.join(name), text).unwrap();
    }

    pub fn calls_of(&self, needle: &str) -> usize {
        self.gh()
            .calls()
            .lines()
            .filter(|line| line.contains(needle))
            .count()
    }

    pub fn seed(&self, number: u64) {
        self.write(&format!("view-{number}.json"), &view_json(number, HEAD));
        self.write("graphql-checks.json", &checks_json(HEAD, "FAILURE"));
        self.write("graphql-threads.json", &threads_json());
        self.write(&format!("diff-{number}.patch"), &diff_text(3));
        self.write("pr-list.json", &list_json(&[number]));
    }
}

pub fn view_json(number: u64, head: &str) -> String {
    json!({
        "number": number,
        "url": format!("https://github.com/zain/site/pull/{number}"),
        "title": "Add the share sheet",
        "body": "Adds a share sheet.",
        "author": { "login": "zain", "is_bot": false },
        "state": "OPEN",
        "isDraft": false,
        "headRefName": "feature",
        "baseRefName": "main",
        "headRefOid": head,
        "reviewDecision": "CHANGES_REQUESTED",
        "mergeable": "MERGEABLE",
        "autoMergeRequest": null,
        "labels": [{ "name": "bug", "id": "L1" }],
        "reviewRequests": [{ "login": "ada" }, { "name": "Core", "slug": "core" }],
        "additions": 12,
        "deletions": 2,
        "changedFiles": 3,
        "updatedAt": "2026-10-26T08:45:00Z",
    })
    .to_string()
}

pub fn checks_json(head: &str, conclusion: &str) -> String {
    let run = json!({
        "__typename": "CheckRun", "name": "test", "status": "COMPLETED",
        "conclusion": conclusion,
        "detailsUrl": "https://github.com/zain/site/actions/runs/9001",
        "startedAt": "2026-10-26T09:00:00Z", "completedAt": "2026-10-26T09:01:31Z",
        "isRequired": true,
    });

    graphql(json!({
        "headRefOid": head,
        "viewerDidAuthor": true,
        "viewerLatestReviewRequest": null,
        "commits": { "nodes": [{ "commit": { "statusCheckRollup": {
            "contexts": { "totalCount": 1, "nodes": [run] }
        } } }] },
    }))
}

pub fn threads_json() -> String {
    let comment = json!({
        "databaseId": 5001, "author": { "login": "reviewer", "__typename": "User" },
        "body": "Why not close on blur?", "createdAt": "2026-10-26T08:30:00Z",
        "url": "https://github.com/zain/site/pull/12#discussion_r5001",
    });

    graphql(json!({
        "comments": { "totalCount": 0, "nodes": [] },
        "reviews": { "totalCount": 0, "nodes": [] },
        "reviewThreads": { "totalCount": 1, "nodes": [{
            "id": "PRRT_1", "isResolved": false, "isOutdated": false,
            "viewerCanResolve": true, "path": "src/a.ts", "line": 2,
            "startLine": null, "diffSide": "RIGHT",
            "comments": { "totalCount": 1, "nodes": [comment] },
        }] },
    }))
}

fn graphql(pull: Value) -> String {
    json!({ "data": { "repository": { "pullRequest": pull } } }).to_string()
}

pub fn diff_text(files: usize) -> String {
    (0..files)
        .map(|index| {
            format!(
                "diff --git a/src/f{index}.ts b/src/f{index}.ts\n--- a/src/f{index}.ts\n+++ b/src/f{index}.ts\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n"
            )
        })
        .collect()
}

pub fn list_json(numbers: &[u64]) -> String {
    let rows: Vec<Value> = numbers
        .iter()
        .map(|number| {
            json!({
                "number": number,
                "url": format!("https://github.com/zain/site/pull/{number}"),
                "title": format!("PR {number}"),
                "author": { "login": "zain" },
                "headRefName": "feature", "baseRefName": "main", "isDraft": false,
                "state": "OPEN", "labels": [],
                "statusCheckRollup": [{ "status": "COMPLETED", "conclusion": "FAILURE" }],
                "reviewDecision": "", "reviewRequests": [], "mergeable": "MERGEABLE",
                "additions": 3, "deletions": 1, "updatedAt": "2026-10-26T08:45:00Z",
            })
        })
        .collect();

    Value::Array(rows).to_string()
}

pub async fn journal_with_pr_events(client: &Client) -> Vec<Value> {
    let head = crate::support::flow::head(client).await;
    let mut stream = crate::support::sse::SseStream::open_headers(
        client,
        "/v1/events?after=0",
        &[("X-Markhor-Worktrees", "1")],
    )
    .await;
    let mut events: Vec<Value> = stream
        .events_until(head, crate::support::flow::WAIT)
        .await
        .iter()
        .map(|event| serde_json::to_value(event).unwrap())
        .collect();
    let world = PrWorld::start().await;

    world.seed(12);
    world.get("/12?refresh=1").await;

    let pr_side = journal(&world.world.binary.client).await;

    events.extend(
        pr_side
            .iter()
            .map(|event| serde_json::to_value(event).unwrap()),
    );

    events
}
