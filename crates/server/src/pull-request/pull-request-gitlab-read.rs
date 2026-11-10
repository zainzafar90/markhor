use std::path::Path;

use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_detail::{PrFiles, PrHeader};
use markhor_contract::pull_request_facts::{PrCut, PrFailure, PrFailureClass};
use markhor_contract::pull_request_list::{PrListFilter, PrListRow};

use crate::git::capped::{Ended, Flow, run_lines};
use crate::git::command::{Tool, ToolError};
use crate::pull_request::failure::{classify, failure};
use crate::pull_request::gh::{JSON_CAP, limits};
use crate::pull_request::gitlab::{header_of, rows_of};
use crate::pull_request::gitlab_approvals::approvals;
use crate::pull_request::gitlab_args::{GitlabProject, api_args, list_args, view_args};
use crate::pull_request::gitlab_files::files_of;
use crate::pull_request::gitlab_mr_pipeline::{MrPipeline, mr_pipeline_of};
use crate::pull_request::gitlab_patch::require_head;
use crate::pull_request::gitlab_sections::diffs_path;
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

pub async fn read_json(dir: &Path, args: &[String]) -> Result<String, PrFailure> {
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
    Ok(view_pipeline(dir, project, number).await?.0)
}

pub async fn view_pipeline(
    dir: &Path,
    project: &GitlabProject,
    number: u64,
) -> Result<(PrHeader, MrPipeline), PrFailure> {
    let text = read_json(dir, &view_args(project, number)).await?;

    Ok((header_of(&text, &project.path)?, mr_pipeline_of(&text)?))
}

pub async fn conversation(
    dir: &Path,
    project: &GitlabProject,
    header: &PrHeader,
) -> Result<PrConversation, PrFailure> {
    let path = discussions_path(&project.path, header.number);
    let talk = async {
        let text = read_json(dir, &api_args(project, path)).await?;
        let more = is_full_page(&text) && {
            let probe = discussions_probe_path(&project.path, header.number);

            has_rows(&read_json(dir, &api_args(project, probe)).await?)
        };

        conversation_of(&text, &header.url, &header.head_sha, more)
    };
    let (talk, reviews) = tokio::join!(talk, approvals(dir, project, header.number));
    let mut talk = talk?;
    /* approvals may be off; comments must survive */
    let reviews = reviews.unwrap_or_else(|failed| {
        tracing::warn!(number = header.number, class = ?failed.class, "gitlab approvals unread");

        Vec::new()
    });

    talk.reviews_cut = PrCut {
        shown: u32::try_from(reviews.len()).unwrap_or(u32::MAX),
        total: u32::try_from(reviews.len()).unwrap_or(u32::MAX),
    };
    talk.reviews = reviews;

    Ok(talk)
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
