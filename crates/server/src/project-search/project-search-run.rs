use std::path::Path;
use std::time::Duration;

use tokio::sync::Semaphore;
use zenro_contract::project_search::ProjectSearchFile;
use zenro_contract::reply::ErrorCode;

use crate::git::capped::{Ended, Flow, Limits, run_lines};
use crate::git::command::Tool;
use crate::op_error::OpError;
use crate::project_search::args::{Mode, grep_args};
use crate::project_search::index_run::{Answer, INDEX_WAIT, indexed};
use crate::project_search::index_store::IndexStore;
use crate::project_search::parse::{Collector, parse_record};
use crate::project_search::request::SearchRequest;

pub const TIMEOUT: Duration = Duration::from_secs(5);

/* what git may print before it is stopped; the index path counts it too */
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

const LIMITS: Limits = Limits {
    max_bytes: MAX_BYTES,
    max_line: 64 * 1024,
    timeout: TIMEOUT,
};

/* a stale search dies on its client drop; one box, one user */
const MAX_RUNNING: usize = 16;

static RUNNING: Semaphore = Semaphore::const_new(MAX_RUNNING);

#[derive(Debug)]
pub struct Searched {
    pub files: Vec<ProjectSearchFile>,
    pub capped: bool,
    pub partial: bool,
    pub indexing: bool,
}

enum Pass {
    Done(Searched),
    NotARepo,
}

/* dropping this future kills git; that is how a superseded search stops */
pub async fn search(
    root: &Path,
    request: &SearchRequest,
    store: &IndexStore,
) -> Result<Searched, OpError> {
    let _slot = RUNNING
        .try_acquire()
        .map_err(|_| OpError::rejected(ErrorCode::RateLimited, "too many searches are running"))?;

    inside_root(root, request).await?;

    let indexing = match indexed(store, root, request, INDEX_WAIT).await? {
        Answer::Done(searched) => return Ok(searched),
        Answer::Indexing => true,
        Answer::Unavailable => false,
    };
    let mut searched = git_search(root, request).await?;

    searched.indexing = indexing;

    Ok(searched)
}

async fn git_search(root: &Path, request: &SearchRequest) -> Result<Searched, OpError> {
    match pass(root, request, Mode::Repo).await? {
        Pass::Done(searched) => Ok(searched),
        Pass::NotARepo => match pass(root, request, Mode::NoIndex).await? {
            Pass::Done(searched) => Ok(searched),
            Pass::NotARepo => Err(OpError::rejected(
                ErrorCode::NotAGitRepo,
                "this folder cannot be searched",
            )),
        },
    }
}

/* a folder filter may not resolve outside the chat folder */
async fn inside_root(root: &Path, request: &SearchRequest) -> Result<(), OpError> {
    let Some(within) = &request.within else {
        return Ok(());
    };
    let missing = || OpError::rejected(ErrorCode::PathNotFound, "no such folder to search in");
    let root = tokio::fs::canonicalize(root).await.map_err(|_| missing())?;
    let target = tokio::fs::canonicalize(root.join(within))
        .await
        .map_err(|_| missing())?;

    if !target.starts_with(&root) {
        return Err(OpError::rejected(
            ErrorCode::PathOutsideHome,
            "the folder resolves outside the chat folder",
        ));
    }

    Ok(())
}

async fn pass(root: &Path, request: &SearchRequest, mode: Mode) -> Result<Pass, OpError> {
    let args = grep_args(request, mode);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mut collector = Collector::default();
    let mut sink = |line: &[u8]| match parse_record(line) {
        Some(record) => collector.accept(record),
        None => Flow::Continue,
    };
    let ended = run_lines(Tool::Git, root, &args, LIMITS, &mut sink).await?;
    let (files, capped) = collector.finish();
    let searched = |partial| {
        Pass::Done(Searched {
            files,
            capped,
            partial,
            indexing: false,
        })
    };

    match ended {
        Ended::Stopped => Ok(searched(false)),
        Ended::ByteCap | Ended::TimedOut => Ok(searched(true)),
        Ended::Exited {
            code: Some(0 | 1), ..
        } => Ok(searched(false)),
        Ended::Exited { stderr, .. } if mode == Mode::Repo && is_not_a_repo(&stderr) => {
            Ok(Pass::NotARepo)
        }
        Ended::Exited { stderr, .. } if request.regex => Err(OpError::invalid(format!(
            "invalid regular expression: {}",
            stderr.trim_start_matches("fatal: ")
        ))),
        Ended::Exited { stderr, .. } => Err(OpError::rejected(
            ErrorCode::GitFailed,
            format!("git grep failed: {stderr}"),
        )),
    }
}

fn is_not_a_repo(stderr: &str) -> bool {
    stderr.contains("not a git repository")
}
