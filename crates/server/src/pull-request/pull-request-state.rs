use std::future::Future;
use std::time::Duration;

use markhor_contract::git_status::ChecksSummary;
use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_detail::{PrCheckState, PrHeader};
use markhor_contract::pull_request_facts::{PrFailure, PrPart};
use markhor_contract::pull_request_list::PrListRow;
use markhor_contract::pull_request_stack::PrStack;
use serde_json::Value;

use crate::pull_request::cache::TtlCache;
use crate::pull_request::checks::ChecksRead;
use crate::pull_request::cooldown::Cooldown;
use crate::pull_request::diff::DiffRead;
use crate::pull_request::list::fetch_limit;
use crate::pull_request::repo::Scope;

pub const LIST_TTL: Duration = Duration::from_secs(30);
pub const DETAIL_TTL: Duration = Duration::from_secs(60);
pub const PENDING_CHECKS_TTL: Duration = Duration::from_secs(15);
/* settled checks only change on a push */
pub const SETTLED_CHECKS_TTL: Duration = Duration::from_secs(300);
pub const IDENTITY_TTL: Duration = Duration::from_secs(600);

const DETAILS_KEPT: usize = 24;
const DIFFS_KEPT: usize = 4;

/* the largest open-PR list fetched for one repo */
#[derive(serde::Serialize)]
pub struct HeldRows {
    pub rows: Vec<Value>,
    pub complete: bool,
}

impl HeldRows {
    pub fn covers(&self, cursor: usize) -> bool {
        self.complete || self.rows.len() >= fetch_limit(cursor)
    }
}

pub struct ListRead {
    pub repo: String,
    pub rows: Vec<PrListRow>,
    pub next_cursor: Option<String>,
    pub stacks: Vec<PrStack>,
}

pub struct PrCaches {
    cooldown: Cooldown,
    pub list: TtlCache<String, HeldRows>,
    pub identity: TtlCache<String, String>,
    pub header: TtlCache<String, PrHeader>,
    pub checks: TtlCache<String, ChecksRead>,
    pub conversation: TtlCache<String, PrConversation>,
    pub diff: TtlCache<String, DiffRead>,
}

impl Default for PrCaches {
    fn default() -> Self {
        Self {
            cooldown: Cooldown::default(),
            list: TtlCache::new(DETAILS_KEPT),
            identity: TtlCache::new(DETAILS_KEPT),
            header: TtlCache::new(DETAILS_KEPT),
            checks: TtlCache::new(DETAILS_KEPT),
            conversation: TtlCache::new(DETAILS_KEPT),
            diff: TtlCache::new(DIFFS_KEPT),
        }
    }
}

impl PrCaches {
    pub async fn load<V, Fut>(
        &self,
        scope: Scope<'_>,
        force: bool,
        load: impl FnOnce() -> Fut,
    ) -> Result<V, PrFailure>
    where
        Fut: Future<Output = Result<V, PrFailure>>,
    {
        self.cooldown.read(scope.key(0), force, load).await
    }

    /* forget only the written parts */
    pub fn forget_parts(&self, scope: Scope<'_>, number: u64, parts: &[PrPart]) {
        let key = scope.key(number);

        for part in parts {
            match part {
                PrPart::Header => self.header.forget(&key),
                PrPart::Checks => self.checks.forget(&key),
                PrPart::Conversation => self.conversation.forget(&key),
                PrPart::Files => self.diff.forget(&key),
            }
        }

        if parts
            .iter()
            .any(|part| matches!(part, PrPart::Header | PrPart::Checks))
        {
            self.list.clear();
        }
    }
}

pub fn checks_ttl(read: &ChecksRead) -> Duration {
    let any_pending = read
        .checks
        .checks
        .iter()
        .any(|check| check.state == PrCheckState::Pending);

    if read.checks.summary == ChecksSummary::Pending || any_pending {
        PENDING_CHECKS_TTL
    } else {
        SETTLED_CHECKS_TTL
    }
}

/* an unverified diff is never reused */
pub fn diff_ttl(read: &DiffRead) -> Duration {
    if read.head.is_empty() {
        Duration::ZERO
    } else {
        DETAIL_TTL
    }
}

#[cfg(test)]
#[path = "pull-request-scope-cooldown-tests.rs"]
mod scope_cooldown_tests;
