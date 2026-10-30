use markhor_contract::checkpoint::{
    CheckpointFacts, CheckpointKind, CheckpointReason, CheckpointStatus, FileChange,
};

use crate::checkpoint::snapshot::{CaptureFail, Taken};
use crate::checkpoint::summary::Summary;
use crate::checkpoint::untracked::Skipped;

/* what a capture becomes in the database and the journal */
pub struct Built {
    pub scope_cwd: Option<String>,
    pub facts: CheckpointFacts,
    pub files: Vec<FileChange>,
    pub skips: Vec<Skipped>,
}

pub fn build(
    kind: CheckpointKind,
    taken: Result<Taken, CaptureFail>,
    summary: Option<Summary>,
) -> Built {
    let mut facts = empty(kind);
    let mut skips = Vec::new();
    let mut scope_cwd = None;

    match taken {
        Ok(taken) => {
            scope_cwd = Some(taken.cwd);
            facts.status = CheckpointStatus::Ready;
            facts.tree_id = Some(taken.tree);
            facts.head = taken.head;
            facts.skipped = taken.skipped_total;
            skips = taken.skipped;

            if taken.skipped_total > 0 {
                mark(
                    &mut facts,
                    CheckpointStatus::Partial,
                    CheckpointReason::TooBig,
                );
            }
        }
        Err(CaptureFail::NotGit) => mark(
            &mut facts,
            CheckpointStatus::Missing,
            CheckpointReason::NotGit,
        ),
        Err(CaptureFail::TimedOut) => mark(
            &mut facts,
            CheckpointStatus::Missing,
            CheckpointReason::TimedOut,
        ),
        Err(CaptureFail::Failed(_)) => mark(
            &mut facts,
            CheckpointStatus::Error,
            CheckpointReason::Failed,
        ),
    }

    Built {
        scope_cwd,
        files: fold_summary(&mut facts, summary),
        facts,
        skips,
    }
}

pub fn empty(kind: CheckpointKind) -> CheckpointFacts {
    CheckpointFacts {
        kind,
        status: CheckpointStatus::Missing,
        reason: None,
        tree_id: None,
        head: None,
        skipped: 0,
        files: 0,
        added: 0,
        deleted: 0,
        standin: false,
    }
}

fn mark(facts: &mut CheckpointFacts, status: CheckpointStatus, reason: CheckpointReason) {
    facts.status = status;
    facts.reason = Some(reason);
}

/* totals count every path; rows keep only the first MAX */
fn fold_summary(facts: &mut CheckpointFacts, summary: Option<Summary>) -> Vec<FileChange> {
    let Some(summary) = summary else {
        return Vec::new();
    };

    facts.files = summary.total;
    facts.added = summary.changes.iter().map(|change| change.added).sum();
    facts.deleted = summary.changes.iter().map(|change| change.deleted).sum();

    if summary.total > summary.changes.len() as u64 {
        mark(facts, CheckpointStatus::Partial, CheckpointReason::TooBig);
    }

    summary.changes
}
