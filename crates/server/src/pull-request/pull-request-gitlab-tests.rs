use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_facts::Mergeable;
use markhor_contract::pull_request_list::{PrListFilter, PrListState};

use crate::pull_request::gitlab::{header_of, project_of_remote, rows_of};
use crate::pull_request::gitlab_args::{
    GitlabProject, api_args, list_args, page_of, probe_page, unsupported_filter, view_args,
};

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
        let project = project_of_remote(url).unwrap();

        assert_eq!(project.path, "g/sub/app", "{url}");
        assert!(project.host.starts_with("gitlab."), "{url}");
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

fn project() -> GitlabProject {
    project_of_remote("https://gitlab.example.com/g/app.git").unwrap()
}

#[test]
fn list_args_follow_the_filter() {
    let filter = PrListFilter {
        state: PrListState::Merged,
        label: Some("bug".to_owned()),
        draft: true,
        ..PrListFilter::default()
    };
    let args = list_args(&project(), &filter, 100, 3);

    assert_eq!(
        args[..4],
        ["mr", "list", "--repo", "https://gitlab.example.com/g/app"]
    );
    assert!(args.windows(2).any(|pair| pair == ["--per-page", "100"]));
    assert!(args.windows(2).any(|pair| pair == ["--page", "3"]));
    assert!(args.contains(&"--merged".to_owned()) && args.contains(&"--draft".to_owned()));
    assert!(args.contains(&"--label=bug".to_owned()));
}

#[test]
fn every_call_pins_the_remote_host() {
    let view = view_args(&project(), 7);

    assert_eq!(view[2], "7");
    assert_eq!(view[4], "https://gitlab.example.com/g/app");
    assert_eq!(
        api_args(&project(), "projects/g%2Fapp/x".to_owned()),
        [
            "api",
            "--hostname",
            "gitlab.example.com",
            "projects/g%2Fapp/x"
        ]
    );
}

#[test]
fn cursors_map_to_pages_and_offsets() {
    assert_eq!(page_of(0), (1, 0));
    assert_eq!(page_of(50), (1, 50));
    assert_eq!(page_of(100), (2, 0));
    assert_eq!(page_of(150), (2, 50));
}

#[test]
fn unportable_filters_are_refused() {
    let mine = PrListFilter {
        mine: true,
        ..PrListFilter::default()
    };
    let asked = PrListFilter {
        review_requested: true,
        ..PrListFilter::default()
    };

    assert!(unsupported_filter(&mine).is_some());
    assert!(unsupported_filter(&asked).is_some());
    assert!(
        unsupported_filter(&PrListFilter {
            draft: true,
            ..PrListFilter::default()
        })
        .is_none()
    );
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

#[test]
fn the_probe_reads_the_first_row_after_the_page() {
    assert_eq!(probe_page(1), 101);
    assert_eq!(probe_page(2), 201);
}
