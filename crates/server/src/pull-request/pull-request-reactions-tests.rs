use super::*;
use crate::pull_request::threads_shape::RawReactors;

fn group(content: &str, total: u32, mine: bool) -> RawReactionGroup {
    RawReactionGroup {
        content: content.to_owned(),
        mine,
        reactors: RawReactors { total },
    }
}

#[test]
fn counts_keep_my_state_and_drop_empty_or_unknown_groups() {
    let counts = counts_of(vec![
        group("THUMBS_UP", 3, true),
        group("HEART", 0, false),
        group("NEW_KIND", 2, false),
        group("EYES", 1, false),
    ]);

    assert_eq!(
        counts,
        vec![
            PrReactionCount {
                content: PrReaction::ThumbsUp,
                count: 3,
                mine: true
            },
            PrReactionCount {
                content: PrReaction::Eyes,
                count: 1,
                mine: false
            },
        ]
    );
}

#[test]
fn every_reaction_has_a_host_name() {
    assert_eq!(host_name(PrReaction::ThumbsDown), "THUMBS_DOWN");
    assert_eq!(host_name(PrReaction::Hooray), "HOORAY");
}
