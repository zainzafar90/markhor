/* ported from T3 Code (MIT): packages/source-control-github/src/server/gitHubPullRequestJson.ts */
use markhor_contract::pull_request_conversation::PrReactionCount;
use markhor_contract::pull_request_write::PrReaction;

use crate::pull_request::threads_shape::RawReactionGroup;

const NAMES: [(PrReaction, &str); 8] = [
    (PrReaction::ThumbsUp, "THUMBS_UP"),
    (PrReaction::ThumbsDown, "THUMBS_DOWN"),
    (PrReaction::Laugh, "LAUGH"),
    (PrReaction::Hooray, "HOORAY"),
    (PrReaction::Confused, "CONFUSED"),
    (PrReaction::Heart, "HEART"),
    (PrReaction::Rocket, "ROCKET"),
    (PrReaction::Eyes, "EYES"),
];

/* the host's GraphQL name */
pub fn host_name(content: PrReaction) -> &'static str {
    NAMES
        .iter()
        .find(|(each, _)| *each == content)
        .map_or("", |(_, name)| name)
}

/* empty groups and unknown kinds drop */
pub fn counts_of(groups: Vec<RawReactionGroup>) -> Vec<PrReactionCount> {
    let mut counts = Vec::new();

    for group in groups {
        let Some((content, _)) = NAMES.iter().find(|(_, name)| *name == group.content) else {
            continue;
        };

        if group.reactors.total == 0 {
            continue;
        }

        counts.push(PrReactionCount {
            content: *content,
            count: group.reactors.total,
            mine: group.mine,
        });
    }

    counts
}

#[cfg(test)]
#[path = "pull-request-reactions-tests.rs"]
mod tests;
