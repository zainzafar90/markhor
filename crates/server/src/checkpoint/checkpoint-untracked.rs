use std::path::Path;

use crate::checkpoint::name_bytes::os_path;

pub const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_FILES: usize = 10_000;
pub const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;
/* skips are counted past this, paths not kept */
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
    pub accepted: Vec<Vec<u8>>,
    pub skipped: Vec<Skipped>,
    pub skipped_total: u64,
}

#[derive(Debug)]
pub enum Unit {
    File(Vec<u8>),
    /* files None means folder exceeded the budget */
    Dir {
        path: Vec<u8>,
        files: Option<Vec<Vec<u8>>>,
    },
}

struct Costed {
    path: String,
    files: Vec<Vec<u8>>,
    bytes: u64,
}

type SizeOf<'a> = &'a dyn Fn(&[u8]) -> Option<u64>;

/* biggest units first, so source keeps showing */
pub fn plan_untracked(units: Vec<Unit>, size_of: SizeOf) -> UntrackedPlan {
    let mut plan = UntrackedPlan::default();
    let mut costed = Vec::new();

    for unit in units {
        costed.extend(cost(unit, &mut plan, size_of));
    }

    let mut files: usize = costed.iter().map(|unit| unit.files.len()).sum();
    let mut bytes: u64 = costed.iter().map(|unit| unit.bytes).sum();

    if files > MAX_FILES || bytes > MAX_TOTAL_BYTES {
        drop_biggest(&mut costed, &mut plan, &mut files, &mut bytes);
    }

    plan.accepted = costed.into_iter().flat_map(|unit| unit.files).collect();

    plan
}

fn cost(unit: Unit, plan: &mut UntrackedPlan, size_of: SizeOf) -> Option<Costed> {
    let (raw_path, listed, folder) = match unit {
        Unit::File(path) => (path.clone(), Some(vec![path]), false),
        Unit::Dir { path, files } => (path, files, true),
    };
    let path = match String::from_utf8(raw_path.clone()) {
        Ok(path) => path,
        /* folder listings use text names */
        Err(_) if folder => {
            skip(plan, "(not utf-8)".to_owned(), SkipWhy::BadName);

            return None;
        }
        Err(_) => shown(&raw_path),
    };

    if path.starts_with(".markhor-worktrees/") {
        return None;
    }

    let Some(listed) = listed else {
        skip(plan, path, SkipWhy::OverBudget);

        return None;
    };
    let mut unit = Costed {
        path,
        files: Vec::new(),
        bytes: 0,
    };

    for raw in listed {
        keep_file(raw, &mut unit, plan, size_of);
    }

    (!unit.files.is_empty()).then_some(unit)
}

fn keep_file(raw: Vec<u8>, unit: &mut Costed, plan: &mut UntrackedPlan, size_of: SizeOf) {
    if raw.ends_with(b"/") {
        return skip(plan, shown(&raw), SkipWhy::NestedRepo);
    }

    match size_of(&raw) {
        None => {}
        Some(size) if size > MAX_FILE_BYTES => skip(plan, shown(&raw), SkipWhy::TooBig),
        Some(size) => {
            unit.bytes += size;
            unit.files.push(raw);
        }
    }
}

fn shown(raw: &[u8]) -> String {
    String::from_utf8_lossy(raw).into_owned()
}

fn drop_biggest(
    costed: &mut Vec<Costed>,
    plan: &mut UntrackedPlan,
    files: &mut usize,
    bytes: &mut u64,
) {
    let weight = |unit: &Costed| {
        (unit.files.len() as f64 / MAX_FILES as f64).max(unit.bytes as f64 / MAX_TOTAL_BYTES as f64)
    };
    let mut order: Vec<usize> = (0..costed.len()).collect();

    order.sort_by(|a, b| weight(&costed[*b]).total_cmp(&weight(&costed[*a])));

    let mut doomed = Vec::new();

    for at in order {
        if *files <= MAX_FILES && *bytes <= MAX_TOTAL_BYTES {
            break;
        }

        *files -= costed[at].files.len();
        *bytes -= costed[at].bytes;
        doomed.push(at);
    }

    doomed.sort_unstable_by(|a, b| b.cmp(a));

    for at in doomed {
        let unit = costed.remove(at);

        skip(plan, unit.path, SkipWhy::OverBudget);
    }
}

fn skip(plan: &mut UntrackedPlan, path: String, why: SkipWhy) {
    plan.skipped_total += 1;

    if plan.skipped.len() < SKIP_PATHS_KEPT {
        plan.skipped.push(Skipped { path, why });
    }
}

/* symlink counts as own length; never followed */
pub fn size_on_disk(root: &Path, relative: &[u8]) -> Option<u64> {
    std::fs::symlink_metadata(root.join(os_path(relative)?))
        .ok()
        .map(|meta| meta.len())
}

#[cfg(test)]
#[path = "checkpoint-untracked-tests.rs"]
mod tests;
