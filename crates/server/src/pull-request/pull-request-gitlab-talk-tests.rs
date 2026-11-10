use markhor_contract::pull_request_conversation::PrSide;

use crate::pull_request::gitlab_talk::{
    conversation_of, discussions_probe_path, has_rows, is_full_page,
};

const URL: &str = "https://gitlab.com/g/sub/app/-/merge_requests/7";

const DISCUSSIONS: &str = r#"[
 {"id":"d1","individual_note":true,"notes":[
  {"id":11,"body":"Looks good","author":{"username":"amy"},"created_at":"2026-11-01T10:00:00.000Z","system":false}]},
 {"id":"d2","individual_note":true,"notes":[
  {"id":12,"body":"added 1 commit","author":{"username":"zain"},"created_at":"2026-11-01T11:00:00.000Z","system":true}]},
 {"id":"d3","individual_note":false,"notes":[
  {"id":13,"body":"rename this","author":{"username":"amy"},"created_at":"2026-11-01T12:00:00.000Z","system":false,
   "type":"DiffNote","resolved":true,"position":{"new_path":"a.rs","old_path":"a.rs","new_line":3,"old_line":null}},
  {"id":14,"body":"done","author":{"username":"zain"},"created_at":"2026-11-01T13:00:00.000Z","system":false}]},
 {"id":"d4","individual_note":false,"notes":[
  {"id":15,"body":"question","author":null,"created_at":"2026-11-01T14:00:00.000Z","system":false,
   "position":{"new_path":null,"old_path":"d.rs","new_line":null,"old_line":1}},
  {"id":16,"body":"bot says","author":{"username":"ci","bot":true},"created_at":"2026-11-01T15:00:00.000Z"}]}
]"#;

#[test]
fn conversation_skips_system_notes_and_keeps_diff_threads() {
    let talk = conversation_of(DISCUSSIONS, URL, "h1", false).unwrap();
    let ids: Vec<&str> = talk.comments.iter().map(|c| c.id.as_str()).collect();

    assert_eq!(ids, ["11"]);
    assert_eq!(
        talk.comments[0].url.as_deref(),
        Some(&*format!("{URL}#note_11"))
    );
    assert_eq!(talk.threads.len(), 2);

    let first = &talk.threads[0];

    assert_eq!(
        (first.path.as_str(), first.line, first.side),
        ("a.rs", Some(3), PrSide::Right)
    );
    assert!(first.resolved && !first.can_resolve);
    assert_eq!(first.comments.len(), 2);

    let second = &talk.threads[1];

    assert_eq!((second.line, second.side), (Some(1), PrSide::Left));
    assert_eq!(second.comments[0].author, "ghost");
    assert!(second.comments[1].bot);
    assert!(talk.reviews.is_empty());
    assert_eq!(talk.comments_cut.total, 1);
}

#[test]
fn a_full_discussion_page_probes_before_it_marks_the_cut() {
    let one = r#"{"id":"x","individual_note":true,"notes":[{"id":1,"body":"hi","author":{"username":"a"},"created_at":"t"}]}"#;
    let full = format!("[{}]", vec![one; 100].join(","));
    let talk = conversation_of(&full, URL, "h1", true).unwrap();

    assert!(is_full_page(&full) && !is_full_page(&format!("[{one}]")));
    assert!(has_rows(&format!("[{one}]")) && !has_rows("[]"));
    assert!(discussions_probe_path("g/app", 7).ends_with("per_page=1&page=101"));
    assert_eq!((talk.comments.len(), talk.comments_cut.total), (100, 101));
    assert_eq!(
        conversation_of(&full, URL, "h1", false)
            .unwrap()
            .comments_cut
            .total,
        100
    );
    assert!(conversation_of("{}", URL, "h1", false).is_err());
}

#[test]
fn a_thread_on_an_older_head_is_outdated() {
    let note = |sha: &str| {
        format!(
            r#"[{{"id":"t","notes":[{{"id":1,"body":"x","author":{{"username":"a"}},"created_at":"t","position":{{"new_path":"a.rs","new_line":2,"head_sha":"{sha}"}}}}]}}]"#
        )
    };

    assert!(
        conversation_of(&note("old"), URL, "h1", false)
            .unwrap()
            .threads[0]
            .outdated
    );
    assert!(
        !conversation_of(&note("h1"), URL, "h1", false)
            .unwrap()
            .threads[0]
            .outdated
    );
}
