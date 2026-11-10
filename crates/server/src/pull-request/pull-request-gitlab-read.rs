use std::path::Path;

use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_detail::{PrChecks, PrFiles, PrHeader};
use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use markhor_contract::pull_request_list::{PrListFilter, PrListRow};

use crate::git::capped::{Ended, Flow, run_lines};
use crate::git::command::{Tool, ToolError};
use crate::pull_request::failure::{classify, failure};
use crate::pull_request::gh::{JSON_CAP, limits};
use crate::pull_request::gitlab::{header_of, rows_of};
use crate::pull_request::gitlab_args::{GitlabProject, api_args, list_args, view_args};
use crate::pull_request::gitlab_files::files_of;
use crate::pull_request::gitlab_patch::require_head;
use crate::pull_request::gitlab_sections::{
    checks_of, diffs_path, empty_checks, jobs_path, latest_pipeline, pipelines_path,
};
use crate::pull_request::gitlab_talk::{
    conversation_of, discussions_path, discussions_probe_path, has_rows, is_full_page,
};
use crate::pull_request::json::unreadable;

pub const DIFF_CAP: usize = 8 * 1024 * 1024;

/* same deadline and failure classes as gh reads */
pub async fn read_capped(dir: &Path, args: &[String], cap: usize) -> Result<String, PrFailure> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    let mut sink = |line: &[u8]| {
        out.extend_from_slice(line);
        out.push(b'\n');

        Flow::Continue
    };
    let ended = run_lines(Tool::Glab, dir, &args, limits(cap), &mut sink)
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

async fn read_json(dir: &Path, args: &[String]) -> Result<String, PrFailure> {
    read_capped(dir, args, JSON_CAP).await
}

pub async fn list(
    dir: &Path,
    project: &GitlabProject,
    filter: &PrListFilter,
    per_page: usize,
    page: usize,
) -> Result<Vec<PrListRow>, PrFailure> {
    rows_of(&read_json(dir, &list_args(project, filter, per_page, page)).await?)
}

pub async fn view(dir: &Path, project: &GitlabProject, number: u64) -> Result<PrHeader, PrFailure> {
    header_of(
        &read_json(dir, &view_args(project, number)).await?,
        &project.path,
    )
}

/* jobs of the pipeline on this head */
pub async fn checks(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
    head: &str,
) -> Result<PrChecks, PrFailure> {
    let path = pipelines_path(&project.path, number);
    let text = read_json(dir, &api_args(project, path)).await?;
    let Some((pipeline, sha)) = latest_pipeline(&text)? else {
        return Ok(empty_checks(head));
    };

    if sha != head {
        return Ok(empty_checks(head));
    }

    let jobs = jobs_path(&project.path, pipeline);

    checks_of(&read_json(dir, &api_args(project, jobs)).await?, head)
}

pub async fn conversation(
    dir: &Path,
    project: &GitlabProject,
    header: &PrHeader,
) -> Result<PrConversation, PrFailure> {
    let path = discussions_path(&project.path, header.number);
    let text = read_json(dir, &api_args(project, path)).await?;

    let more = is_full_page(&text) && {
        let probe = discussions_probe_path(&project.path, header.number);

        has_rows(&read_json(dir, &api_args(project, probe)).await?)
    };

    conversation_of(&text, &header.url, &header.head_sha, more)
}

pub async fn files(
    dir: &Path,
    project: &GitlabProject,
    header: &PrHeader,
) -> Result<PrFiles, PrFailure> {
    let args = api_args(project, diffs_path(&project.path, header.number));
    let text = read_capped(dir, &args, DIFF_CAP).await?;

    /* diffs are unversioned; a push mid-read mixes heads */
    require_head(dir, project, header.number, &header.head_sha).await?;

    files_of(&text, &header.head_sha, header.changed_files)
}
