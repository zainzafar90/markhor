use markhor_contract::pull_request_conversation::{PrComment, PrSide, PrThread};
use markhor_contract::pull_request_facts::PrCut;

use super::*;

fn comment(id: &str) -> PrComment {
    PrComment {
        id: id.to_owned(),
        author: "a".to_owned(),
        bot: false,
        body: "b".to_owned(),
        body_cut: false,
        created_at: "t".to_owned(),
        url: None,
        can_edit: false,
        reactions: Vec::new(),
    }
}

fn conversation() -> PrConversation {
    let cut = PrCut { shown: 1, total: 1 };

    PrConversation {
        body_reactions: Vec::new(),
        comments: vec![comment("11")],
        comments_cut: cut,
        reviews: Vec::new(),
        reviews_cut: cut,
        threads: vec![PrThread {
            id: "PRRT_1".to_owned(),
            path: "a.ts".to_owned(),
            line: Some(2),
            start_line: None,
            side: PrSide::Right,
            outdated: false,
            resolved: false,
            can_resolve: true,
            comments: vec![comment("22")],
            comments_cut: cut,
        }],
        threads_cut: cut,
    }
}

#[test]
fn a_comment_is_found_by_its_kind_and_a_stranger_is_not() {
    let found = conversation();

    assert_eq!(kind_in(&found, "11"), Some(Kind::Issue));
    assert_eq!(kind_in(&found, "22"), Some(Kind::Review));
    assert_eq!(kind_in(&found, "33"), None);
}

#[test]
fn each_kind_has_its_own_rest_family_and_reactions_a_tail() {
    assert_eq!(
        path_of("z/r", Kind::Issue, "11", ""),
        "repos/z/r/issues/comments/11"
    );
    assert_eq!(
        path_of("z/r", Kind::Review, "22", "/reactions"),
        "repos/z/r/pulls/comments/22/reactions"
    );
}

#[test]
fn reactions_use_the_host_names() {
    assert_eq!(reaction_name(PrReaction::ThumbsUp), "+1");
    assert_eq!(reaction_name(PrReaction::ThumbsDown), "-1");
    assert_eq!(reaction_name(PrReaction::Hooray), "hooray");
}
