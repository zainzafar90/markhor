use std::path::Path;

use markhor_contract::transfer::{Refusal, RefusalReason};
use markhor_contract::transfer_steps::FolderFacts;

use crate::git::redact::redact;
use crate::git::remote::push_remote;
use crate::git::repo::{commit_of, current_branch, git, require_repo};
use crate::op_error::OpError;
use crate::transfer::file_hash::sha256_file;
use crate::transfer::patch::{Patch, build_patch};
use crate::transfer::source_remote::resolve_remote;

pub enum FolderRead {
    Folder(FolderFacts),
    Refused(Refusal),
}

/* worktree's branch point; else the branch itself */
pub struct Base {
    pub branch: String,
    pub commit: String,
}

pub struct FolderRequest<'a> {
    pub cwd: &'a Path,
    pub project_name: String,
    pub base: Option<Base>,
    pub scratch: &'a Path,
    pub patch_out: &'a Path,
}

fn refused(reason: RefusalReason, message: &str) -> FolderRead {
    FolderRead::Refused(Refusal {
        reason,
        message: message.to_owned(),
    })
}

/* reads git, builds the patch; never writes folder */
pub async fn read_folder(request: FolderRequest<'_>) -> Result<FolderRead, OpError> {
    let cwd = request.cwd;

    require_repo(cwd).await?;

    let Some(branch) = current_branch(cwd).await? else {
        return Ok(refused(
            RefusalReason::DetachedHead,
            "The folder is on a detached HEAD; check out a branch first",
        ));
    };

    let url = match remote_url(cwd, &branch).await? {
        Ok(url) => url,
        Err(message) => return Ok(refused(RefusalReason::NoRemote, &message)),
    };

    let head_commit = commit_of(cwd, "HEAD").await?;

    let (patch_bytes, uncommitted_files) =
        match build_patch(cwd, request.scratch, request.patch_out).await? {
            Patch::Built { bytes, files } => (bytes, files),
            Patch::LfsPointers => {
                return Ok(refused(
                    RefusalReason::PatchTooBig,
                    "The uncommitted changes include Git LFS files; commit and push them first",
                ));
            }
            Patch::TooBig => {
                return Ok(refused(
                    RefusalReason::PatchTooBig,
                    "The uncommitted changes are too big to carry; commit and push them first",
                ));
            }
        };

    let patch_sha256 = match patch_bytes {
        0 => None,
        _ => Some(sha256_file(request.patch_out.to_path_buf()).await?),
    };

    let base = request.base.unwrap_or_else(|| Base {
        branch: branch.clone(),
        commit: head_commit.clone(),
    });

    Ok(FolderRead::Folder(FolderFacts {
        project_name: request.project_name,
        remote_url: url,
        branch,
        head_commit,
        base_branch: base.branch,
        base_commit: base.commit,
        uncommitted_files,
        patch_bytes,
        patch_sha256,
    }))
}

/* Err: why no remote names repo; credentials stay */
async fn remote_url(cwd: &Path, branch: &str) -> Result<Result<String, String>, OpError> {
    let name = match push_remote(cwd, branch).await {
        Ok(Some(name)) => name,
        Ok(None) => {
            return Ok(Err(
                "This repo has no remote to find it by on the other machine".to_owned(),
            ));
        }
        Err(OpError::Rejected { .. }) => match resolve_remote(cwd, branch).await? {
            Ok(name) => name,
            Err(why) => return Ok(Err(why)),
        },
        Err(other) => return Err(other),
    };

    let url = git(cwd, &["remote", "get-url", &name]).await?;

    Ok(Ok(shareable_url(&url)))
}

/* query/fragment can carry tokens; naming needs neither */
fn shareable_url(url: &str) -> String {
    let redacted = redact(url);

    match redacted.contains("://") {
        true => redacted
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .to_owned(),
        false => redacted,
    }
}

#[cfg(test)]
mod tests {
    use super::shareable_url;

    #[test]
    fn a_remote_url_leaves_without_userinfo_query_or_fragment() {
        assert_eq!(
            shareable_url("https://u:p@host.io/a/b.git?access_token=abc#frag"),
            "https://host.io/a/b.git"
        );

        assert_eq!(shareable_url("git@host.io:a/b.git"), "git@host.io:a/b.git");
        assert_eq!(shareable_url("/srv/repos/a?b"), "/srv/repos/a?b");
    }
}
