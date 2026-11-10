use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_facts::Mergeable;
use markhor_contract::pull_request_list::{PrListFilter, PrListState};

use crate::pull_request::gitlab::{header_of, list_args, project_of_remote, rows_of, view_args};

/* hand-written from glab mr list/view -F json */
const LIST: &str = r#"[
 {"iid":7,"title":"Add login","web_url":"https://gitlab.com/g/sub/app/-/merge_requests/7",
  "author":{"id":1,"username":"zain","name":"Zain"},"source_branch":"feat/login","target_branch":"main",
  "state":"opened","draft":false,"labels":["bug"],"updated_at":"2026-11-01T10:00:00.000Z"},
 {"iid":6,"title":"Draft: wip","web_url":"https://gitlab.com/g/sub/app/-/merge_requests/6",
  "author":null,"source_branch":"wip","target_branch":"main","state":"opened","draft":true,
  "updated_at":"2026-10-01T10:00:00.000Z"},
 {"iid":5,"title":"Old","web_url":"https://gitlab.com/g/sub/app/-/merge_requests/5",
  "author":{"username":"amy"},"source_branch":"old","target_branch":"main","state":"merged",
  "updated_at":"2026-09-01T10:00:00.000Z"}
]"#;

const VIEW: &str = r#"{"iid":7,"title":"Add login","description":"Adds login.",
 "web_url":"https://gitlab.com/g/sub/app/-/merge_requests/7","author":{"username":"zain"},
 "source_branch":"feat/login","target_branch":"main","sha":"abc123","state":"opened",
 "has_conflicts":true,"merge_when_pipeline_succeeds":true,"labels":["bug"],
 "reviewers":[{"username":"amy"}],"changes_count":"1000+","updated_at":"2026-11-01T10:00:00.000Z"}"#;

#[test]
fn gitlab_remotes_name_the_project_path() {
    for url in [
        "https://gitlab.com/g/sub/app.git",
        "git@gitlab.com:g/sub/app.git",
        "ssh://git@gitlab.com/g/sub/app",
        "https://tok@gitlab.example.com/g/sub/app/",
    ] {
        assert_eq!(
            project_of_remote(url).as_deref(),
            Some("g/sub/app"),
            "{url}"
        );
    }
}

#[test]
fn lookalike_hosts_and_odd_paths_are_not_gitlab() {
    for url in [
        "https://github.com/g/app.git",
        "https://notgitlab.com/g/app.git",
        "https://evil.example/gitlab.com/g/app.git",
        "https://gitlab.com/app.git",
        "https://gitlab.com/g/../app.git",
        "https://gitlab.com/g/ap p.git",
    ] {
        assert!(project_of_remote(url).is_none(), "{url}");
    }
}

#[test]
fn list_args_follow_the_filter() {
    let filter = PrListFilter {
        state: PrListState::Merged,
        label: Some("bug".to_owned()),
        ..PrListFilter::default()
    };
    let args = list_args("g/app", &filter, 21);

    assert_eq!(args[..3], ["mr", "list", "--repo"]);
    assert!(args.contains(&"21".to_owned()) && args.contains(&"--merged".to_owned()));
    assert!(args.contains(&"--label=bug".to_owned()));
    assert_eq!(view_args("g/app", 7)[2], "7");
}

#[test]
fn a_listed_merge_request_reads_as_a_row() {
    let rows = rows_of(LIST).unwrap();

    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].number, 7);
    assert_eq!(rows[0].author, "zain");
    assert_eq!(rows[0].head_branch, "feat/login");
    assert_eq!(rows[0].state, PrState::Open);
    assert_eq!(rows[1].state, PrState::Draft);
    assert_eq!(rows[1].author, "ghost");
    assert_eq!(rows[2].state, PrState::Merged);
}

#[test]
fn a_viewed_merge_request_reads_as_a_header() {
    let header = header_of(VIEW, "g/sub/app").unwrap();

    assert_eq!(header.repo, "g/sub/app");
    assert_eq!(header.head_sha, "abc123");
    assert_eq!(header.mergeable, Mergeable::Conflicting);
    assert!(header.auto_merge);
    assert_eq!(header.reviewers, ["amy"]);
    assert_eq!(header.changed_files, Some(1000));
    assert_eq!(header.body, "Adds login.");
}

#[test]
fn unreadable_json_is_a_failure_not_a_panic() {
    assert!(rows_of("not json").is_err());
    assert!(header_of(r#"{"iid":1}"#, "g/app").is_err());
}
