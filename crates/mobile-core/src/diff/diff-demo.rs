use markhor_contract::git::{DiffFile, DiffFileStatus, DiffPatch, DiffReply};
use markhor_contract::ids::{ConversationId, EnvironmentId};

const PATCH: &str = "diff --git a/src/main.rs b/src/main.rs\n--- a/src/main.rs\n+++ b/src/main.rs\n@@ -1,3 +1,3 @@\n fn main() {\n-    println!(\"hello\");\n+    println!(\"hello, world\");\n }\n";

fn plain(path: &str, status: DiffFileStatus, additions: u32, deletions: u32) -> DiffFile {
    DiffFile {
        path: path.to_owned(),
        old_path: None,
        status,
        additions: Some(additions),
        deletions: Some(deletions),
        patch: DiffPatch::Text {
            text: String::new(),
        },
    }
}

pub fn demo_diff(environment_id: EnvironmentId, conversation_id: ConversationId) -> DiffReply {
    DiffReply {
        environment_id,
        conversation_id,
        branch: Some("demo".to_owned()),
        base_branch: "main".to_owned(),
        base_commit: "0000000".to_owned(),
        has_remote: false,
        files: vec![
            DiffFile {
                path: "src/main.rs".to_owned(),
                old_path: None,
                status: DiffFileStatus::Modified,
                additions: Some(1),
                deletions: Some(1),
                patch: DiffPatch::Text {
                    text: PATCH.to_owned(),
                },
            },
            plain("src/theme.rs", DiffFileStatus::Added, 84, 0),
            plain("docs/theme-notes.md", DiffFileStatus::Modified, 12, 3),
            plain("src/settings.rs", DiffFileStatus::Modified, 84, 21),
        ],
        truncated: false,
    }
}
