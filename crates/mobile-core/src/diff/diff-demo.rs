use markhor_contract::git::{DiffFile, DiffFileStatus, DiffPatch, DiffReply};
use markhor_contract::ids::{ConversationId, EnvironmentId};

const PATCH: &str = "diff --git a/src/main.rs b/src/main.rs\n--- a/src/main.rs\n+++ b/src/main.rs\n@@ -1,3 +1,3 @@\n fn main() {\n-    println!(\"hello\");\n+    println!(\"hello, world\");\n }\n";

pub fn demo_diff(environment_id: EnvironmentId, conversation_id: ConversationId) -> DiffReply {
    DiffReply {
        environment_id,
        conversation_id,
        branch: Some("demo".to_owned()),
        base_branch: "main".to_owned(),
        base_commit: "0000000".to_owned(),
        has_remote: false,
        files: vec![DiffFile {
            path: "src/main.rs".to_owned(),
            old_path: None,
            status: DiffFileStatus::Modified,
            additions: Some(1),
            deletions: Some(1),
            patch: DiffPatch::Text {
                text: PATCH.to_owned(),
            },
        }],
        truncated: false,
    }
}
