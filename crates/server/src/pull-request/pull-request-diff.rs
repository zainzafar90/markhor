use zenro_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffFileStatus, DiffPatch};
use zenro_contract::pull_request_detail::PrFile;

use crate::git::diff_header::header_path;
use crate::git::diff_parse::PatchBudget;
use crate::git::redact::redact;

/* empty head means unverified */
#[derive(Debug, Default)]
pub struct DiffRead {
    pub head: String,
    pub files: Vec<PrFile>,
    pub patches: Vec<DiffPatch>,
    pub total: u32,
}

struct Open {
    header: String,
    old_path: Option<String>,
    new_path: Option<String>,
    added: bool,
    deleted: bool,
    binary: bool,
    in_hunks: bool,
    over: bool,
    bytes: u64,
    additions: u32,
    deletions: u32,
    text: Vec<u8>,
}

impl Open {
    fn new(header: &[u8]) -> Self {
        Self {
            header: String::from_utf8_lossy(header).trim_end().to_owned(),
            old_path: None,
            new_path: None,
            added: false,
            deleted: false,
            binary: false,
            in_hunks: false,
            over: false,
            bytes: 0,
            additions: 0,
            deletions: 0,
            text: Vec::new(),
        }
    }

    fn push(&mut self, line: &[u8]) {
        if !self.in_hunks && !self.read_meta(line) {
            return;
        }

        self.bytes += line.len() as u64 + 1;

        match line.first() {
            Some(b'+') => self.additions += 1,
            Some(b'-') => self.deletions += 1,
            _ => {}
        }

        if self.bytes > DIFF_FILE_PATCH_CAP_BYTES {
            self.over = true;
            self.text = Vec::new();
        } else if !self.over {
            self.text.extend_from_slice(line);
            self.text.push(b'\n');
        }
    }

    fn read_meta(&mut self, line: &[u8]) -> bool {
        let text = String::from_utf8_lossy(line);

        if line.starts_with(b"@@") {
            self.in_hunks = true;

            return true;
        }

        if text.starts_with("new file mode") {
            self.added = true;
        } else if text.starts_with("deleted file mode") {
            self.deleted = true;
        } else if let Some(from) = text.strip_prefix("rename from ") {
            self.old_path = Some(from.trim_end().to_owned());
        } else if let Some(to) = text.strip_prefix("rename to ") {
            self.new_path = Some(to.trim_end().to_owned());
        } else if text.starts_with("Binary files") || text.starts_with("GIT binary patch") {
            self.binary = true;
        }

        false
    }

    fn settle(self, budget: &mut PatchBudget) -> (PrFile, DiffPatch) {
        let path = header_path(&self.header, self.new_path.as_deref())
            .unwrap_or_else(|| self.header.clone());
        let text = (!self.over).then(|| String::from_utf8_lossy(&self.text).into_owned());
        let patch = budget.settle(text, self.bytes, self.binary);
        let status = if self.new_path.is_some() {
            DiffFileStatus::Renamed
        } else if self.added {
            DiffFileStatus::Added
        } else if self.deleted {
            DiffFileStatus::Deleted
        } else {
            DiffFileStatus::Modified
        };
        let counted = (!self.binary).then_some((self.additions, self.deletions));
        let file = PrFile {
            path,
            old_path: self.old_path,
            status,
            additions: counted.map(|(added, _)| added),
            deletions: counted.map(|(_, deleted)| deleted),
            binary: self.binary,
            too_large: matches!(patch, DiffPatch::TooLarge { .. }),
        };

        (file, patch)
    }
}

#[derive(Default)]
pub struct Collector {
    read: DiffRead,
    current: Option<Open>,
    budget: PatchBudget,
}

impl Collector {
    /* redact before capping */
    pub fn push_line(&mut self, raw: &[u8]) {
        let redacted = redact(&String::from_utf8_lossy(raw));
        let line = redacted.as_bytes();

        if let Some(header) = line.strip_prefix(b"diff --git ") {
            self.close();
            self.read.total += 1;

            if self.read.files.len() < DIFF_FILE_CAP {
                self.current = Some(Open::new(header));
            }
        } else if let Some(open) = self.current.as_mut() {
            open.push(line);
        }
    }

    fn close(&mut self) {
        if let Some(open) = self.current.take() {
            let (file, patch) = open.settle(&mut self.budget);

            self.read.files.push(file);
            self.read.patches.push(patch);
        }
    }

    /* a capped last file has a partial patch */
    pub fn finish(mut self, capped: bool) -> DiffRead {
        if let Some(open) = self.current.as_mut() {
            open.over |= capped;
        }

        self.close();

        self.read
    }
}

#[cfg(test)]
#[path = "pull-request-diff-tests.rs"]
mod tests;
