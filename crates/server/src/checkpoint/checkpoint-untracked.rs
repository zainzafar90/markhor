use std::path::Path;

pub const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_FILES: usize = 10_000;
pub const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
/* skips are counted past this, but paths are not kept */
pub const SKIP_PATHS_KEPT: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipWhy {
    TooBig,
    OverBudget,
    NestedRepo,
    BadName,
}

impl SkipWhy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TooBig => "too_big",
            Self::OverBudget => "over_budget",
            Self::NestedRepo => "nested_repo",
            Self::BadName => "bad_name",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub path: String,
    pub why: SkipWhy,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct UntrackedPlan {
    pub accepted: Vec<String>,
    pub skipped: Vec<Skipped>,
    pub skipped_total: u64,
}

/* which untracked files fit the budgets; size None means gone */
pub fn plan_untracked(
    entries: Vec<Vec<u8>>,
    size_of: impl Fn(&str) -> Option<u64>,
) -> UntrackedPlan {
    let mut plan = UntrackedPlan::default();
    let mut bytes = 0_u64;

    for raw in entries {
        let Ok(path) = String::from_utf8(raw) else {
            skip(&mut plan, "(not utf-8)".to_owned(), SkipWhy::BadName);
            continue;
        };

        if path.starts_with(".zenro-worktrees/") {
            continue;
        }

        let verdict = if path.ends_with('/') {
            Some(SkipWhy::NestedRepo)
        } else {
            match size_of(&path) {
                None => continue,
                Some(size) if size > MAX_FILE_BYTES => Some(SkipWhy::TooBig),
                Some(size) if over_budget(&plan, bytes, size) => Some(SkipWhy::OverBudget),
                Some(size) => {
                    bytes += size;
                    None
                }
            }
        };

        match verdict {
            None => plan.accepted.push(path),
            Some(why) => skip(&mut plan, path, why),
        }
    }

    plan
}

fn over_budget(plan: &UntrackedPlan, bytes: u64, size: u64) -> bool {
    plan.accepted.len() >= MAX_FILES || bytes + size > MAX_TOTAL_BYTES
}

fn skip(plan: &mut UntrackedPlan, path: String, why: SkipWhy) {
    plan.skipped_total += 1;

    if plan.skipped.len() < SKIP_PATHS_KEPT {
        plan.skipped.push(Skipped { path, why });
    }
}

/* a symlink counts as its own length; it is never followed */
pub fn size_on_disk(root: &Path, relative: &str) -> Option<u64> {
    std::fs::symlink_metadata(root.join(relative))
        .ok()
        .map(|meta| meta.len())
}
