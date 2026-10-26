use std::time::Duration;

use crate::peer::route_table::{BLOCKED, FORWARDED, SHELL_SEGMENTS};

const STREAM_HEADERS: Duration = Duration::from_secs(10);
/* past the browser's 60 s git budget */
const CALL_DEADLINE: Duration = Duration::from_secs(90);
/* a move's slow steps */
const TRANSFER_DEADLINE: Duration = Duration::from_secs(180);
/* past the browser's 8 min publish budget */
const PUBLISH_DEADLINE: Duration = Duration::from_secs(9 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forward {
    /* only the headers have a deadline */
    Stream(Duration),
    Call(Duration),
}

impl Forward {
    pub fn deadline(self) -> Duration {
        match self {
            Self::Stream(deadline) | Self::Call(deadline) => deadline,
        }
    }
}

/* rest is the raw path after the peer's /v1/ */
pub fn forward_rule(rest: &str) -> Option<Forward> {
    let segments: Vec<&str> = rest.split('/').collect();

    if !segments.iter().all(|segment| is_plain_segment(segment)) {
        return None;
    }

    let first = segments.first()?;

    if !FORWARDED.contains(first) || BLOCKED.contains(&rest) {
        return None;
    }

    if segments
        .iter()
        .any(|segment| SHELL_SEGMENTS.contains(segment))
    {
        return None;
    }

    if rest == "events" {
        return Some(Forward::Stream(STREAM_HEADERS));
    }

    if segments.last() == Some(&"publish") || is_git_action(&segments) {
        return Some(Forward::Call(PUBLISH_DEADLINE));
    }

    if is_slow_transfer_step(&segments) {
        return Some(Forward::Call(TRANSFER_DEADLINE));
    }

    Some(Forward::Call(CALL_DEADLINE))
}

/* a move's plan, lock, begin, apply and commit copy rows and run repo commands */
fn is_slow_transfer_step(segments: &[&str]) -> bool {
    matches!(
        segments,
        ["transfers", "target-plan"]
            | ["transfers", _, "source", _, "plan" | "lock"]
            | ["transfers", _, "target", "begin" | "apply" | "commit" | "abort"]
    )
}

/* conversations/{id}/git/{commit,push,...}; reads keep the short budget */
fn is_git_action(segments: &[&str]) -> bool {
    matches!(
        segments,
        [
            "conversations",
            _,
            "git",
            "commit" | "push" | "pr" | "merge" | "switch" | "branch"
        ]
    )
}

fn is_plain_segment(segment: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';

    !segment.is_empty() && segment.bytes().all(allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_routes_are_never_forwarded_so_the_hub_is_not_a_shell_on_the_mac() {
        let id = "01920000-0000-7000-8000-000000000001";

        for rest in [
            format!("conversations/{id}/terminals"),
            format!("terminals/{id}/input"),
            format!("terminals/{id}/output"),
            "terminal/access".to_owned(),
            format!("terminal/devices/{id}"),
        ] {
            assert_eq!(forward_rule(&rest), None, "{rest}");
        }
    }

    #[test]
    fn preview_routes_are_never_forwarded_so_the_hub_is_not_a_door_to_the_macs_dev_servers() {
        let id = "01920000-0000-7000-8000-000000000001";

        for rest in [
            format!("conversations/{id}/preview/servers"),
            format!("conversations/{id}/preview/slots"),
            format!("conversations/{id}/preview/slots/0/ticket"),
            format!("conversations/{id}/preview/slots/0/close"),
        ] {
            assert_eq!(forward_rule(&rest), None, "{rest}");
        }
    }

    #[test]
    fn agent_routes_forward_so_the_hub_lists_and_updates_each_machine() {
        for rest in ["agents", "agents/codex/update"] {
            assert_eq!(
                forward_rule(rest),
                Some(Forward::Call(CALL_DEADLINE)),
                "{rest}"
            );
        }
    }

    #[test]
    fn chat_routes_forward_with_their_deadlines() {
        let id = "01920000-0000-7000-8000-000000000001";

        assert_eq!(
            forward_rule("events"),
            Some(Forward::Stream(STREAM_HEADERS))
        );
        assert_eq!(
            forward_rule(&format!("conversations/{id}/commands")),
            Some(Forward::Call(CALL_DEADLINE))
        );
        assert_eq!(
            forward_rule(&format!("conversations/{id}/publish")),
            Some(Forward::Call(PUBLISH_DEADLINE))
        );
        assert!(forward_rule("projects").is_some());

        for action in ["commit", "push", "pr", "merge"] {
            assert_eq!(
                forward_rule(&format!("conversations/{id}/git/{action}")),
                Some(Forward::Call(PUBLISH_DEADLINE)),
                "{action}"
            );
        }

        assert_eq!(
            forward_rule(&format!("conversations/{id}/git/status")),
            Some(Forward::Call(CALL_DEADLINE))
        );
    }

    #[test]
    fn group_sends_reach_a_peer_through_the_hub_so_a_phone_can_compare() {
        let id = "01920000-0000-7000-8000-000000000001";

        assert_eq!(
            forward_rule("chat-groups"),
            Some(Forward::Call(CALL_DEADLINE))
        );
        assert_eq!(
            forward_rule(&format!("chat-groups/{id}/keep")),
            Some(Forward::Call(CALL_DEADLINE))
        );
    }

    #[test]
    fn browse_disk_imports_hub_routes_and_traversal_are_refused() {
        for path in [
            "browse",
            "projects/open",
            "projects/clone",
            "peers",
            "peers/mac/v1/events",
            "conversations/../browse",
            "conversations/%2e%2e/browse",
            "conversations//x",
            "",
        ] {
            assert_eq!(forward_rule(path), None, "{path}");
        }
    }
}
