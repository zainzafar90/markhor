use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_detail::PrCheckState;

use crate::pull_request::gitlab_mr_pipeline::{MrPipeline, confirmed_pipeline, mr_pipeline_of};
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
fn the_pipeline_keeps_its_project_when_the_head_matches() {
    let head = "ffffffffffffffffffffffffffffffffffffffff";
    let text = format!(r#"[{{"id":7,"project_id":42,"sha":"{head}"}}]"#);

    assert_eq!(head_pipeline(&text, head).unwrap(), Some((7, Some(42))));
    assert_eq!(
        head_pipeline(&text, &head.to_uppercase()).unwrap(),
        Some((7, Some(42)))
    );
}

#[test]
fn a_pipeline_from_an_older_head_is_ignored() {
    let stale = r#"[{"id":7,"project_id":42,"sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]"#;

    assert_eq!(
        head_pipeline(stale, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
        None
    );
    assert_eq!(head_pipeline(r#"[{"id":8}]"#, "bbbb").unwrap(), None);
}

#[test]
fn an_empty_pipeline_list_has_no_head_pipeline() {
    assert_eq!(head_pipeline("[]", "bbbb").unwrap(), None);
}

const MERGED: &str =
    r#"[{"id":9,"project_id":3,"sha":"cccccccccccccccccccccccccccccccccccccccc"}]"#;

#[test]
fn a_merged_result_pipeline_the_mr_names_is_the_head_pipeline() {
    let named = mr_pipeline_of(r#"{"head_pipeline":{"id":9,"status":"failed"}}"#).unwrap();

    assert_eq!(named, MrPipeline::Id(9));
    assert_eq!(
        confirmed_pipeline(MERGED, HEAD, named).unwrap(),
        Some((9, Some(3)))
    );
}

#[test]
fn a_pipeline_the_mr_does_not_name_is_ignored() {
    assert_eq!(
        confirmed_pipeline(MERGED, HEAD, MrPipeline::Id(8)).unwrap(),
        None
    );
    assert_eq!(
        confirmed_pipeline(MERGED, HEAD, MrPipeline::Absent).unwrap(),
        None
    );
}

#[test]
fn an_unreported_head_pipeline_leaves_checks_unknown() {
    assert_eq!(mr_pipeline_of("{}").unwrap(), MrPipeline::Unreported);
    assert_eq!(
        mr_pipeline_of(r#"{"head_pipeline":null}"#).unwrap(),
        MrPipeline::Absent
    );
    assert!(confirmed_pipeline(MERGED, HEAD, MrPipeline::Unreported).is_err());
    assert_eq!(
        confirmed_pipeline("[]", HEAD, MrPipeline::Unreported).unwrap(),
        None
    );
}

#[test]
fn a_named_pipeline_from_an_older_head_leaves_checks_unknown() {
    let stale = r#"[{"id":9,"project_id":3,"ref":"feature","sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]"#;
    let merged = r#"[{"id":9,"project_id":3,"ref":"refs/merge-requests/4/merge","sha":"cccccccccccccccccccccccccccccccccccccccc"}]"#;

    assert!(confirmed_pipeline(stale, HEAD, MrPipeline::Id(9)).is_err());
    assert_eq!(
        confirmed_pipeline(merged, HEAD, MrPipeline::Id(9)).unwrap(),
        Some((9, Some(3)))
    );
}

#[test]
fn a_stale_pipeline_is_not_no_checks_but_no_pipeline_is() {
    let stale = r#"[{"id":9,"project_id":3,"ref":"feature","sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]"#;

    assert!(confirmed_pipeline(stale, HEAD, MrPipeline::Id(9)).is_err());
    assert_eq!(
        confirmed_pipeline("[]", HEAD, MrPipeline::Absent).unwrap(),
        None
    );
}
