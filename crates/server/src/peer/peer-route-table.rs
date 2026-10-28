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

/* a move's plan, lock, begin, apply and commit copy rows and run repo commands */
pub fn is_slow_transfer_step(segments: &[&str]) -> bool {
    matches!(
        segments,
        ["transfers", "target-plan"]
            | ["transfers", _, "source", _, "plan" | "lock"]
            | [
                "transfers",
                _,
                "target",
                "begin" | "apply" | "commit" | "abort"
            ]
    )
}
