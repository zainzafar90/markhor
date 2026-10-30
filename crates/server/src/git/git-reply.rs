use markhor_contract::git_action::{GitActionKind, GitActionReply};
use markhor_contract::ids::{ConversationId, EnvironmentId};

/* no commit and no pull request until added */
pub fn action_reply(
    environment_id: EnvironmentId,
    conversation_id: ConversationId,
    action: GitActionKind,
    done: bool,
    branch: Option<String>,
) -> GitActionReply {
    GitActionReply {
        environment_id,
        conversation_id,
        action,
        done,
        branch,
        commit: None,
        pr_url: None,
        pr_number: None,
        queued: false,
    }
}

pub fn queued(reply: GitActionReply) -> GitActionReply {
    GitActionReply {
        queued: true,
        ..reply
    }
}

pub fn with_commit(reply: GitActionReply, commit: String) -> GitActionReply {
    GitActionReply {
        commit: Some(commit),
        ..reply
    }
}

pub fn with_pr(reply: GitActionReply, url: String, number: u64) -> GitActionReply {
    GitActionReply {
        pr_url: Some(url),
        pr_number: Some(number),
        ..reply
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_starts_bare_and_gains_a_commit_or_pull_request() {
        let base = action_reply(
            EnvironmentId::new_v7(),
            ConversationId::new_v7(),
            GitActionKind::Merge,
            true,
            Some("main".to_owned()),
        );

        assert_eq!(base.commit, None);
        assert_eq!(base.pr_number, None);

        let with = with_pr(with_commit(base, "abc".to_owned()), "u".to_owned(), 7);

        assert_eq!(with.commit.as_deref(), Some("abc"));
        assert_eq!(with.pr_url.as_deref(), Some("u"));
        assert_eq!(with.pr_number, Some(7));
    }
}
