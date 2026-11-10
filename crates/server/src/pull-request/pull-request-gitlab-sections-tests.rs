use markhor_contract::git::DiffFileStatus;
use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_conversation::PrSide;
use markhor_contract::pull_request_detail::PrCheckState;

use crate::pull_request::gitlab_files::files_of;
use crate::pull_request::gitlab_sections::{
    checks_of, diffs_path, jobs_path, latest_pipeline, pipelines_path,
};
use crate::pull_request::gitlab_talk::{
    conversation_of, discussions_path, discussions_probe_path, has_rows, is_full_page,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const URL: &str = "https://gitlab.com/g/sub/app/-/merge_requests/7";

/* hand-written from GitLab REST docs */
const PIPELINES: &str =
    r#"[{"id":99,"iid":4,"status":"failed","sha":"0123456789abcdef0123456789abcdef01234567"}]"#;

const JOBS: &str = r#"[
 {"id":1,"name":"build","status":"success","allow_failure":false,"duration":91.5,
  "web_url":"https://gitlab.com/g/sub/app/-/jobs/1"},
 {"id":2,"name":"lint","status":"failed","allow_failure":true,"duration":null,"web_url":"javascript:x"},
 {"id":3,"name":"deploy","status":"manual","allow_failure":true},
 {"id":4,"name":"test","status":"running","allow_failure":false},
 {"id":5,"name":"e2e","status":"canceled"}
]"#;

const DIFFS: &str = r#"[
 {"old_path":"a.rs","new_path":"a.rs","new_file":false,"renamed_file":false,"deleted_file":false,
  "diff":"@@ -1,2 +1,3 @@\n keep\n-old\n+new\n+more\n\\ No newline at end of file\n"},
 {"old_path":"b.rs","new_path":"c.rs","new_file":false,"renamed_file":true,"deleted_file":false,"diff":""},
 {"old_path":"d.rs","new_path":"d.rs","new_file":false,"renamed_file":false,"deleted_file":true,
  "diff":"@@ -1 +0,0 @@\n-gone\n"},
 {"old_path":"big.rs","new_path":"big.rs","new_file":true,"renamed_file":false,"deleted_file":false,
  "diff":"","too_large":true}
]"#;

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
fn paths_encode_the_project_and_bound_the_page() {
    assert_eq!(
        pipelines_path("g/sub/app", 7),
        "projects/g%2Fsub%2Fapp/merge_requests/7/pipelines?per_page=1"
    );
    assert_eq!(
        jobs_path("g/app", 99),
        "projects/g%2Fapp/pipelines/99/jobs?per_page=101"
    );
    assert!(diffs_path("g/app", 7).ends_with("/merge_requests/7/diffs?per_page=30"));
    assert!(discussions_path("g/app", 7).ends_with("/discussions?per_page=100"));
}

#[test]
fn the_newest_pipeline_is_the_first_and_none_is_no_checks() {
    assert_eq!(
        latest_pipeline(PIPELINES).unwrap(),
        Some((99, HEAD.to_owned()))
    );
    assert_eq!(latest_pipeline("[]").unwrap(), None);
    assert!(latest_pipeline("{}").is_err());
}

#[test]
fn jobs_map_to_checks_failing_first() {
    let checks = checks_of(JOBS, HEAD).unwrap();
    let names: Vec<&str> = checks.checks.iter().map(|c| c.name.as_str()).collect();
    let state = |name: &str| checks.checks.iter().find(|c| c.name == name).unwrap();

    assert_eq!(names[0], "lint");
    assert_eq!(state("build").state, PrCheckState::Passing);
    assert_eq!(state("build").duration_ms, Some(91_500));
    assert_eq!(state("lint").state, PrCheckState::Failing);
    assert_eq!(state("lint").required, Some(false));
    assert_eq!(state("lint").details_url, None);
    assert_eq!(state("deploy").state, PrCheckState::Skipped);
    assert_eq!(state("test").state, PrCheckState::Pending);
    assert_eq!(state("e2e").state, PrCheckState::Cancelled);
    assert_eq!(checks.summary, ChecksSummary::Failing);
    assert_eq!(checks.cut.shown, 5);
    assert_eq!(checks.cut.total, 5);
}

#[test]
fn a_cut_job_list_is_never_passing() {
    let job = r#"{"name":"j","status":"success"}"#;
    let text = format!("[{}]", vec![job; 101].join(","));
    let checks = checks_of(&text, HEAD).unwrap();

    assert_eq!(checks.cut.shown, 100);
    assert_eq!(checks.cut.total, 101);
    assert_eq!(checks.summary, ChecksSummary::Pending);
}

#[test]
fn checks_need_a_full_head_and_readable_json() {
    assert!(checks_of(JOBS, "").is_err());
    assert!(checks_of("nope", HEAD).is_err());
}

#[test]
fn diffs_map_to_files_with_counts() {
    let files = files_of(DIFFS, HEAD, Some(250)).unwrap();
    let [edited, renamed, deleted, big] = &files.files[..] else {
        panic!("four files");
    };

    assert_eq!((edited.additions, edited.deletions), (Some(2), Some(1)));
    assert_eq!(edited.status, DiffFileStatus::Modified);
    assert_eq!(renamed.status, DiffFileStatus::Renamed);
    assert_eq!(renamed.path, "c.rs");
    assert_eq!(renamed.old_path.as_deref(), Some("b.rs"));
    assert_eq!(renamed.additions, None);
    assert_eq!(deleted.status, DiffFileStatus::Deleted);
    assert_eq!(deleted.path, "d.rs");
    assert_eq!(deleted.deletions, Some(1));
    assert!(big.too_large);
    assert_eq!(big.status, DiffFileStatus::Added);
    assert_eq!((files.cut.shown, files.cut.total), (4, 250));
    assert_eq!(files.head_sha, HEAD);
}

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
