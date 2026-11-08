use markhor_contract::git::{DIFF_FILE_CAP, DiffFileStatus, DiffPatch};
use markhor_contract::pull_request_detail::PrFile;

use crate::git::diff_parse::PatchBudget;
use crate::git::diff_section::Accumulator;

/* empty head means unverified */
#[derive(Debug, Default, serde::Serialize)]
pub struct DiffRead {
    pub head: String,
    pub files: Vec<PrFile>,
    pub patches: Vec<DiffPatch>,
    pub total: u32,
}

fn settle(open: Accumulator, budget: &mut PatchBudget) -> (PrFile, DiffPatch) {
    let (section, facts) = open.finish_lenient();
    let patch = budget.settle(section.text, section.bytes, section.binary);
    let status = if facts.renamed {
        DiffFileStatus::Renamed
    } else if facts.added {
        DiffFileStatus::Added
    } else if facts.deleted {
        DiffFileStatus::Deleted
    } else {
        DiffFileStatus::Modified
    };
    let counted = (!section.binary).then_some((facts.additions, facts.deletions));
    let file = PrFile {
        path: section.path,
        old_path: facts.old_path,
        status,
        additions: counted.map(|(added, _)| added),
        deletions: counted.map(|(_, deleted)| deleted),
        binary: section.binary,
        too_large: matches!(patch, DiffPatch::TooLarge { .. }),
    };

    (file, patch)
}

#[derive(Default)]
pub struct Collector {
    read: DiffRead,
    current: Option<Accumulator>,
    budget: PatchBudget,
}

impl Collector {
    pub fn push_line(&mut self, line: &[u8]) {
        if let Some(header) = line.strip_prefix(b"diff --git ") {
            self.close();
            self.read.total += 1;

            if self.read.files.len() < DIFF_FILE_CAP {
                self.current = Some(Accumulator::new(header));
            }
        } else if let Some(open) = self.current.as_mut() {
            open.push_bare(line);
        }
    }

    /* the file's patch is not available to read */
    pub fn omit_patch(&mut self) {
        if let Some(open) = self.current.as_mut() {
            open.push_bare(b"@@ -0,0 +0,0 @@");
            open.skipped(1);
        }
    }

    fn close(&mut self) {
        if let Some(open) = self.current.take() {
            let (file, patch) = settle(open, &mut self.budget);

            self.read.files.push(file);
            self.read.patches.push(patch);
        }
    }

    /* a capped last file has a partial patch */
    pub fn finish(mut self, capped: bool) -> DiffRead {
        if capped && let Some(open) = self.current.as_mut() {
            open.mark_partial();
        }

        self.close();

        self.read
    }
}

#[cfg(test)]
#[path = "pull-request-diff-tests.rs"]
mod tests;
