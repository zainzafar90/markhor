/* reachable through the hub; browse and add-from-disk stay local */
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
    "schedule",
    "transfers",
    "events",
];
pub const BLOCKED: &[&str] = &["projects/open", "projects/clone"];
/* shells and previews stay off the hub */
pub const SHELL_SEGMENTS: &[&str] = &["terminal", "terminals", "preview"];

/* the hub drives a move's steps itself; a browser must not reach them */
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
