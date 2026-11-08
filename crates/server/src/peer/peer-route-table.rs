/* hub-reachable; browse and add-from-disk stay local */
pub const FORWARDED: &[&str] = &[
    "environment",
    "conversations",
    "chat-groups",
    "commands",
    "approvals",
    "questions",
    "projects",
    "worktrees",
    "blobs",
    "attachments",
    "search",
    "models",
    "usage",
    "settings",
    "agents",
    "accounts",
    "schedule",
    "transfers",
    "events",
];
pub const BLOCKED: &[&str] = &["projects/open", "projects/clone"];
/* shells and previews stay off the hub */
pub const SHELL_SEGMENTS: &[&str] = &["terminals", "preview"];

/* hub drives move steps; browsers cannot reach */
pub fn is_transfer_step(segments: &[&str]) -> bool {
    matches!(
        segments,
        ["transfers", "target-plan"]
            | [
                "transfers",
                _,
                "source" | "target" | "source-file" | "target-file",
                ..
            ]
    )
}
