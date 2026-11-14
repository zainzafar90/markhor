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
/* shells, previews and page links stay off the hub */
pub const SHELL_SEGMENTS: &[&str] = &["terminals", "preview", "pages"];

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

#[cfg(test)]
mod tests {
    use crate::peer::route::forward_rule;

    #[test]
    fn page_links_are_never_forwarded_because_the_page_url_is_the_peers() {
        let id = "01920000-0000-7000-8000-000000000001";

        for rest in [
            format!("conversations/{id}/pages"),
            "pages/0123456789abcdef0123456789abcdef/renew".to_owned(),
        ] {
            assert_eq!(forward_rule(&rest), None, "{rest}");
        }
    }
}
