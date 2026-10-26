use std::path::Path;
use std::sync::Arc;

use zenro_contract::git::DiffPatch;
use zenro_contract::git_status::PrState;
use zenro_contract::pull_request_conversation::PrConversation;
use zenro_contract::pull_request_detail::{PrChecks, PrFiles, PrHeader};
use zenro_contract::pull_request_facts::{PrCut, PrFailure, PrSection};

use crate::pull_request::assess::{Facts, Viewer, reason};
use crate::pull_request::checks::ChecksRead;
use crate::pull_request::diff::DiffRead;
use crate::pull_request::diff_read::read_diff;
use crate::pull_request::graphql::{read_checks, read_conversation};
use crate::pull_request::json::unreadable;
use crate::pull_request::state::{DETAIL_TTL, PrCaches, checks_ttl, key_of};
use crate::pull_request::view::read_header;

pub struct Reader<'a> {
    pub dir: &'a Path,
    pub caches: &'a PrCaches,
    pub force: bool,
}

pub struct DetailRead {
    pub header: PrHeader,
    pub checks: PrSection<PrChecks>,
    pub conversation: PrSection<PrConversation>,
    pub files: PrSection<PrFiles>,
}

pub enum PatchRead {
    Found { patch: DiffPatch, repo: String },
    HeadMoved,
    NoFile,
}

pub fn section<T>(read: Result<T, PrFailure>) -> PrSection<T> {
    match read {
        Ok(data) => PrSection::Ready(data),
        Err(failure) => PrSection::Failed(failure),
    }
}

impl Reader<'_> {
    pub async fn header(&self, number: u64, force: bool) -> Result<Arc<PrHeader>, PrFailure> {
        let key = key_of(self.dir, number);

        self.caches
            .header
            .get(key, force, |_| DETAIL_TTL, || read_header(self.dir, number))
            .await
    }

    pub async fn checks(&self, number: u64, force: bool) -> Result<Arc<ChecksRead>, PrFailure> {
        let key = key_of(self.dir, number);

        self.caches
            .checks
            .get(key, force, checks_ttl, || read_checks(self.dir, number))
            .await
    }

    async fn conversation(&self, number: u64) -> Result<Arc<PrConversation>, PrFailure> {
        let key = key_of(self.dir, number);

        self.caches
            .conversation
            .get(
                key,
                self.force,
                |_| DETAIL_TTL,
                || read_conversation(self.dir, number),
            )
            .await
    }

    async fn diff(&self, number: u64, force: bool) -> Result<Arc<DiffRead>, PrFailure> {
        let key = key_of(self.dir, number);

        self.caches
            .diff
            .get(key, force, |_| DETAIL_TTL, || read_diff(self.dir, number))
            .await
    }

    pub async fn detail(&self, number: u64) -> Result<DetailRead, PrFailure> {
        let force = self.force;
        let (header, checks, conversation, diff) = tokio::join!(
            self.header(number, force),
            self.checks(number, force),
            self.conversation(number),
            self.diff(number, force),
        );
        let (header, checks) = self.agree(number, header?, checks).await?;
        let files = diff.map(|read| files_of(&read, &header));
        let facts = facts_of(&header, checks.as_ref().ok());
        let mut header = (*header).clone();

        header.reason = reason(&facts);

        Ok(DetailRead {
            header,
            checks: section(checks.map(|read| read.checks.clone())),
            conversation: section(conversation.map(|read| (*read).clone())),
            files: section(files),
        })
    }

    /* checks only show for the header's head */
    async fn agree(
        &self,
        number: u64,
        header: Arc<PrHeader>,
        checks: Result<Arc<ChecksRead>, PrFailure>,
    ) -> Result<(Arc<PrHeader>, Result<Arc<ChecksRead>, PrFailure>), PrFailure> {
        let moved = checks
            .as_ref()
            .is_ok_and(|read| read.checks.head_sha != header.head_sha);

        if !moved {
            return Ok((header, checks));
        }

        let (header, checks) = tokio::join!(self.header(number, true), self.checks(number, true));
        let header = header?;
        let still_moved = checks
            .as_ref()
            .is_ok_and(|read| read.checks.head_sha != header.head_sha);

        if still_moved {
            return Ok((
                header,
                Err(unreadable("checks", "head moved while reading")),
            ));
        }

        Ok((header, checks))
    }

    pub async fn patch(&self, number: u64, path: &str, head: &str) -> Result<PatchRead, PrFailure> {
        let mut live = self.header(number, false).await?;

        if live.head_sha != head {
            live = self.header(number, true).await?;
        }

        if live.head_sha != head {
            return Ok(PatchRead::HeadMoved);
        }

        let diff = self.diff(number, false).await?;
        let found = diff.files.iter().position(|file| file.path == path);

        Ok(found.map_or(PatchRead::NoFile, |at| PatchRead::Found {
            patch: diff.patches[at].clone(),
            repo: live.repo.clone(),
        }))
    }
}

fn files_of(read: &DiffRead, header: &PrHeader) -> PrFiles {
    let shown = u32::try_from(read.files.len()).unwrap_or(u32::MAX);
    let total = read.total.max(header.changed_files.unwrap_or(0)).max(shown);

    PrFiles {
        head_sha: header.head_sha.clone(),
        files: read.files.clone(),
        cut: PrCut { shown, total },
    }
}

fn facts_of(header: &PrHeader, checks: Option<&Arc<ChecksRead>>) -> Facts {
    Facts {
        open: matches!(header.state, PrState::Open | PrState::Draft),
        draft: header.state == PrState::Draft,
        checks: checks.map(|read| read.checks.summary),
        review: header.review,
        mergeable: header.mergeable,
        viewer: checks.map_or(
            Viewer {
                authored: None,
                requested: None,
            },
            |read| read.viewer,
        ),
    }
}
