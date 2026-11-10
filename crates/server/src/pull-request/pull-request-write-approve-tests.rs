#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::process::{Command, Stdio};

use super::runs_filter;

const RUNS: &str = r#"{"workflow_runs":[
 {"id":1,"head_branch":"fix","pull_requests":[{"number":7}],
  "head_repository":{"full_name":"a/x"},"repository":{"full_name":"o/x"}},
 {"id":2,"head_branch":"fix","pull_requests":[{"number":8}],
  "head_repository":{"full_name":"a/x"},"repository":{"full_name":"o/x"}},
 {"id":3,"head_branch":"fix","pull_requests":[],
  "head_repository":{"full_name":"a/x"},"repository":{"full_name":"o/x"}},
 {"id":4,"head_branch":"other","pull_requests":[],
  "head_repository":{"full_name":"a/x"},"repository":{"full_name":"o/x"}},
 {"id":5,"head_branch":"fix","pull_requests":[{"number":7}],
  "head_repository":{"full_name":"o/x"},"repository":{"full_name":"o/x"}},
 {"id":6,"head_branch":"fix","pull_requests":[],
  "head_repository":{"full_name":"b/x"},"repository":{"full_name":"o/x"}}
]}"#;

#[test]
fn only_fork_runs_of_this_pull_request_are_approved() {
    let mut jq = Command::new("jq")
        .args(["-r", &runs_filter(7, "fix", "a/x")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    jq.stdin.take().unwrap().write_all(RUNS.as_bytes()).unwrap();

    let out = jq.wait_with_output().unwrap();

    assert_eq!(String::from_utf8(out.stdout).unwrap(), "1\n3\n");
}
