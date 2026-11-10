use std::path::Path;

use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use markhor_contract::pull_request_list::{PrListFilter, PrListRow};

use crate::git::capped::{Ended, Flow, run_lines};
use crate::git::command::{Tool, ToolError};
use crate::pull_request::failure::{classify, failure};
use crate::pull_request::gh::{JSON_CAP, limits};
use crate::pull_request::gitlab::{header_of, list_args, rows_of, view_args};
use crate::pull_request::json::unreadable;

/* same deadline and failure classes as gh reads */
async fn read_json(dir: &Path, args: &[String]) -> Result<String, PrFailure> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    let mut sink = |line: &[u8]| {
        out.extend_from_slice(line);
        out.push(b'\n');

        Flow::Continue
    };
    let ended = run_lines(Tool::Glab, dir, &args, limits(JSON_CAP), &mut sink)
        .await
        .map_err(|error| match error {
            ToolError::Missing(_) => failure(PrFailureClass::GhMissing),
            ToolError::Timeout(_) => failure(PrFailureClass::GhTimeout),
            ToolError::Failed(error) => unreadable("glab", error),
        })?;

    match ended {
        Ended::TimedOut => Err(failure(PrFailureClass::GhTimeout)),
        Ended::ByteCap => Err(unreadable("glab", "output is over the size cap")),
        Ended::Exited {
            success: false,
            stderr,
            ..
        } => Err(failure(classify(&stderr))),
        Ended::Stopped | Ended::Exited { .. } => Ok(String::from_utf8_lossy(&out).into_owned()),
    }
}

pub async fn list(
    dir: &Path,
    project: &str,
    filter: &PrListFilter,
    limit: usize,
) -> Result<Vec<PrListRow>, PrFailure> {
    rows_of(&read_json(dir, &list_args(project, filter, limit)).await?)
}

pub async fn view(dir: &Path, project: &str, number: u64) -> Result<PrHeader, PrFailure> {
    header_of(&read_json(dir, &view_args(project, number)).await?, project)
}
