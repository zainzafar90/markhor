use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_detail::PrCheckState;

use crate::pull_request::gitlab_sections::{
    Next, checks_after, checks_of, head_pipeline, job_rows, jobs_probe_path,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn a_blocking_manual_job_is_pending_and_an_optional_one_skipped() {
    let jobs = r#"[
     {"name":"gate","status":"manual","allow_failure":false},
     {"name":"extra","status":"manual","allow_failure":true}]"#;
    let checks = checks_of(jobs, HEAD).unwrap();
    let state = |name: &str| checks.checks.iter().find(|c| c.name == name).unwrap().state;

    assert_eq!(state("gate"), PrCheckState::Pending);
    assert_eq!(state("extra"), PrCheckState::Skipped);
    assert_eq!(checks.summary, ChecksSummary::Pending);
}

#[test]
fn a_row_past_a_full_page_marks_the_cut_and_blocks_passing() {
    let job = r#"{"name":"j","status":"success"}"#;
    let text = format!("[{}]", vec![job; 100].join(","));
    let whole = checks_after(&text, HEAD, Next::Unknown).unwrap();
    let cut = checks_after(&text, HEAD, Next::Row).unwrap();

    assert_eq!(whole.summary, ChecksSummary::Passing);
    assert_eq!((cut.cut.shown, cut.cut.total), (100, 101));
    assert_eq!(cut.summary, ChecksSummary::Pending);
}

#[test]
fn the_probe_reads_the_row_after_a_full_page() {
    assert!(jobs_probe_path("g/app", 9).ends_with("/pipelines/9/jobs?per_page=1&page=101"));
    assert_eq!(job_rows("[]").unwrap(), 0);
    assert_eq!(job_rows(r#"[{"id":1}]"#).unwrap(), 1);
    assert!(job_rows("{}").is_err());
}

#[test]
fn the_pipeline_keeps_its_project_and_ignores_the_sha() {
    let text = r#"[{"id":7,"project_id":42,"sha":"ffffffffffffffffffffffffffffffffffffffff"}]"#;

    assert_eq!(head_pipeline(text).unwrap(), Some((7, Some(42))));
    assert_eq!(head_pipeline(r#"[{"id":8}]"#).unwrap(), Some((8, None)));
    assert_eq!(head_pipeline("[]").unwrap(), None);
}
