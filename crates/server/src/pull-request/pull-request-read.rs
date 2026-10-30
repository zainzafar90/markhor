use std::sync::Arc;

use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_detail::{PrChecks, PrFiles, PrHeader};
use markhor_contract::pull_request_facts::{PrFailure, PrSection};

use crate::pull_request::assess::{Facts, Viewer, reason};
use crate::pull_request::checks::ChecksRead;
use crate::pull_request::diff::DiffRead;
use crate::pull_request::graphql::{read_checks, read_conversation};
use crate::pull_request::json::unreadable;
use crate::pull_request::read_diff::files_of;
use crate::pull_request::repo::Scope;
use crate::pull_request::state::{DETAIL_TTL, PrCaches, checks_ttl};
use crate::pull_request::view::read_header;

pub struct Reader<'a> {
    pub scope: Scope<'a>,
    pub caches: &'a PrCaches,
}

pub struct DetailRead {
    pub header: PrHeader,
    pub checks: PrSection<PrChecks>,
    pub conversation: PrSection<PrConversation>,
    pub files: PrSection<PrFiles>,
}

pub fn section<T>(read: Result<T, PrFailure>) -> PrSection<T> {
    match read {
        Ok(data) => PrSection::Ready(data),
        Err(failure) => PrSection::Failed(failure),
    }
}

type Checks = Result<Arc<ChecksRead>, PrFailure>;
type Diff = Result<Arc<DiffRead>, PrFailure>;

impl Reader<'_> {
    pub async fn header(&self, number: u64, force: bool) -> Result<Arc<PrHeader>, PrFailure> {
        let key = self.scope.key(number);

        self.caches
            .header
            .get(
                key,
                force,
                |_| DETAIL_TTL,
                || {
                    self.caches
                        .load(self.scope, force, || read_header(self.scope, number))
                },
            )
            .await
    }

    /* reread once for another head */
    pub async fn header_at(
        &self,
        number: u64,
        head: &str,
    ) -> Result<Option<Arc<PrHeader>>, PrFailure> {
        let mut live = self.header(number, false).await?;

        if live.head_sha != head {
            live = self.header(number, true).await?;
        }

        Ok((live.head_sha == head).then_some(live))
    }

    pub async fn checks(&self, number: u64, force: bool) -> Checks {
        let key = self.scope.key(number);

        self.caches
            .checks
            .get(key, force, checks_ttl, || {
                self.caches
                    .load(self.scope, force, || read_checks(self.scope, number))
            })
            .await
    }

    pub async fn conversation(
        &self,
        number: u64,
        force: bool,
    ) -> Result<Arc<PrConversation>, PrFailure> {
        let key = self.scope.key(number);

        self.caches
            .conversation
            .get(
                key,
                force,
                |_| DETAIL_TTL,
                || {
                    self.caches
                        .load(self.scope, force, || read_conversation(self.scope, number))
                },
            )
            .await
    }

    pub async fn detail(&self, number: u64, force: bool) -> Result<DetailRead, PrFailure> {
        crate::pull_request::deadline::within(
            self.read_detail(number, force),
            crate::pull_request::gh::GH_DEADLINE,
        )
        .await
    }

    async fn read_detail(&self, number: u64, force: bool) -> Result<DetailRead, PrFailure> {
        let (header, checks, conversation, diff) = tokio::join!(
            self.header(number, force),
            self.checks(number, force),
            self.conversation(number, force),
            self.diff(number, force),
        );
        let (header, checks, diff) = self.agree(number, header?, checks, diff).await?;
        let files = diff.and_then(|read| files_of(&read, &header));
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

    /* sections must match the header's head */
    async fn agree(
        &self,
        number: u64,
        header: Arc<PrHeader>,
        checks: Checks,
        diff: Diff,
    ) -> Result<(Arc<PrHeader>, Checks, Diff), PrFailure> {
        if !moved(&header, &checks, &diff) {
            return Ok((header, checks, diff));
        }

        let (header, checks, diff) = tokio::join!(
            self.header(number, true),
            self.checks(number, true),
            self.diff(number, true)
        );
        let header = header?;
        let checks = checks.and_then(|read| {
            if read.checks.head_sha == header.head_sha {
                return Ok(read);
            }

            Err(unreadable("checks", "head moved while reading"))
        });

        Ok((header, checks, diff))
    }
}

fn moved(header: &PrHeader, checks: &Checks, diff: &Diff) -> bool {
    let checks_moved = checks
        .as_ref()
        .is_ok_and(|read| read.checks.head_sha != header.head_sha);
    let diff_moved = diff.as_ref().is_ok_and(|read| read.head != header.head_sha);

    checks_moved || diff_moved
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
