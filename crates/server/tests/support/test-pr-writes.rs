use serde_json::{Value, json};

use crate::support::binary::spawn_markhor_with;
use crate::support::client::HttpReply;
use crate::support::pull_requests::PrWorld;

pub fn write_body(number: u64, head: &str, write: Value) -> Value {
    json!({ "number": number, "head": head, "write": write })
}

/* a send made of one saved draft revision */
pub fn write_with_revision(number: u64, head: &str, write: Value, revision: u64) -> Value {
    json!({ "number": number, "head": head, "write": write, "draft_revision": revision })
}

impl PrWorld {
    fn prs(&self, tail: &str) -> String {
        format!("/v1/projects/{}/prs{tail}", self.project())
    }

    pub async fn send_write(&self, body: &Value) -> HttpReply {
        let path = self.prs("/write");

        self.world.binary.client.post(&path, body).await
    }

    /* the patient client: a write may run to its deadline */
    pub async fn send_write_patient(&self, body: &Value) -> HttpReply {
        let path = self.prs("/write");

        self.world.binary.client.post_patient(&path, body).await
    }

    pub fn writes(&self) -> Vec<String> {
        std::fs::read_to_string(self.gh().state.join("writes.log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /* the body of the nth write, counting from 1 */
    pub fn stdin(&self, nth: usize) -> String {
        std::fs::read_to_string(self.gh().state.join(format!("stdin-{nth}.txt"))).unwrap()
    }

    pub async fn drafts(&self, number: u64) -> HttpReply {
        self.world
            .binary
            .client
            .get(&self.prs(&format!("/{number}/drafts")))
            .await
    }

    pub async fn put_draft(&self, number: u64, body: &Value) -> HttpReply {
        let path = self.prs(&format!("/{number}/drafts"));

        self.world
            .binary
            .client
            .send("PUT", &path, &[], Some(&body.to_string()))
            .await
    }

    pub async fn discard_draft(&self, number: u64, body: &Value) -> HttpReply {
        let path = self.prs(&format!("/{number}/drafts/discard"));

        self.world.binary.client.post(&path, body).await
    }

    /* a new server process on the same data directory */
    pub async fn restart(&mut self) {
        let home = std::fs::canonicalize(self.dirs.1.path()).unwrap();
        let envs = [
            ("HOME", home.as_path()),
            ("PATH", self.world.gh.path.as_path()),
            ("FAKE_GH_DIR", self.world.gh.state.as_path()),
        ];

        self.world.binary.child.kill().await.unwrap();
        self.world.binary =
            spawn_markhor_with(self.dirs.0.path(), &["--harness", "fake"], &envs).await;
    }
}

pub fn draft_body(kind: &str, thread: Option<&str>, text: &str) -> Value {
    json!({
        "kind": kind,
        "thread_id": thread,
        "text": text,
        "verdict": null,
        "head": null,
        "line_comments": [],
    })
}
