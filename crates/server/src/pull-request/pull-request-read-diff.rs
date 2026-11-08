use std::sync::Arc;

use markhor_contract::git::DiffPatch;
use markhor_contract::pull_request_detail::PrFiles;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::{PrCut, PrFailure};

use crate::pull_request::diff::DiffRead;
use crate::pull_request::diff_read::read_diff;
use crate::pull_request::json::unreadable;
use crate::pull_request::read::Reader;
use crate::pull_request::state::diff_ttl;
use crate::pull_request::view::read_header;

pub enum PatchRead {
    Found { patch: DiffPatch, repo: String },
    HeadMoved,
    NoFile,
}

/* a push mid-read gets one more try */
const ATTEMPTS: usize = 2;

impl Reader<'_> {
    pub async fn diff(&self, number: u64, force: bool) -> Result<Arc<DiffRead>, PrFailure> {
        let key = self.scope.key(number);

        self.caches
            .diff
            .get(key, force, diff_ttl, || self.pinned_diff(number))
            .await
    }

    /* gh cannot pin a diff by sha */
    async fn pinned_diff(&self, number: u64) -> Result<DiffRead, PrFailure> {
        for attempt in 0..ATTEMPTS {
            /* retry follows a push; cached head is stale */
            let before = self.header(number, attempt > 0).await?;
            let mut read = self
                .caches
                .load(self.scope, false, || read_diff(self.scope, number))
                .await?;
            /* a joined read may predate the diff */
            let after = self
                .caches
                .load(self.scope, false, || read_header(self.scope, number))
                .await?;

            if after.head_sha == before.head_sha {
                read.head.clone_from(&after.head_sha);

                return Ok(read);
            }
        }

        /* head stays empty, so nothing reuses it */
        Ok(DiffRead::default())
    }

    /* reread once for another head */
    async fn diff_at(&self, number: u64, head: &str) -> Result<Option<Arc<DiffRead>>, PrFailure> {
        let mut diff = self.diff(number, false).await?;

        if diff.head != head {
            diff = self.diff(number, true).await?;
        }

        Ok((diff.head == head).then_some(diff))
    }

    pub async fn patch(&self, number: u64, path: &str, head: &str) -> Result<PatchRead, PrFailure> {
        crate::pull_request::deadline::within(
            self.read_patch(number, path, head),
            crate::pull_request::gh::GH_DEADLINE,
        )
        .await
    }

    async fn read_patch(
        &self,
        number: u64,
        path: &str,
        head: &str,
    ) -> Result<PatchRead, PrFailure> {
        let Some(live) = self.header_at(number, head).await? else {
            return Ok(PatchRead::HeadMoved);
        };

        let Some(diff) = self.diff_at(number, head).await? else {
            return Ok(PatchRead::HeadMoved);
        };
        let found = diff.files.iter().position(|file| file.path == path);

        Ok(found.map_or(PatchRead::NoFile, |at| PatchRead::Found {
            patch: diff.patches[at].clone(),
            repo: live.repo.clone(),
        }))
    }
}

/* labelled with the verified head */
pub fn files_of(read: &DiffRead, header: &PrHeader) -> Result<PrFiles, PrFailure> {
    if read.head != header.head_sha {
        return Err(unreadable("diff", "head moved while reading"));
    }

    let shown = u32::try_from(read.files.len()).unwrap_or(u32::MAX);
    let total = read.total.max(header.changed_files.unwrap_or(0)).max(shown);

    Ok(PrFiles {
        head_sha: read.head.clone(),
        files: read.files.clone(),
        cut: PrCut { shown, total },
    })
}
