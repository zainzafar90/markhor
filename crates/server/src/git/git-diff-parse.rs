use std::collections::HashMap;

use markhor_contract::git::{
    DIFF_FILE_PATCH_CAP_BYTES, DIFF_TOTAL_PATCH_CAP_BYTES, DiffFileStatus, DiffPatch,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub status: DiffFileStatus,
    pub path: String,
    pub old_path: Option<String>,
}

/* `git diff --name-status -z` */
pub fn parse_name_status(text: &str) -> Vec<Changed> {
    let mut parts = text.split('\0').filter(|part| !part.is_empty());
    let mut changed = Vec::new();

    while let Some(code) = parts.next() {
        let renamed = code.starts_with('R') || code.starts_with('C');
        let first = parts.next().unwrap_or_default().to_owned();
        let (path, old_path) = if renamed {
            (parts.next().unwrap_or_default().to_owned(), Some(first))
        } else {
            (first, None)
        };
        let status = match code.chars().next() {
            Some('A') | Some('C') => DiffFileStatus::Added,
            Some('D') => DiffFileStatus::Deleted,
            Some('R') => DiffFileStatus::Renamed,
            _ => DiffFileStatus::Modified,
        };

        changed.push(Changed {
            status,
            path,
            old_path,
        });
    }

    changed
}

/* `git diff --numstat -z`, by new path; None counts mean binary */
pub fn parse_numstat(text: &str) -> HashMap<String, Option<(u32, u32)>> {
    let mut parts = text.split('\0');
    let mut counts = HashMap::new();

    while let Some(record) = parts.next() {
        if record.is_empty() {
            continue;
        }

        let mut fields = record.splitn(3, '\t');
        let added = fields.next().and_then(|n| n.parse().ok());
        let deleted = fields.next().and_then(|n| n.parse().ok());
        let path = match fields.next() {
            Some("") => {
                parts.next();
                parts.next().unwrap_or_default()
            }
            Some(path) => path,
            None => continue,
        };

        counts.insert(path.to_owned(), added.zip(deleted));
    }

    counts
}

/* keeps text under both caps, counts bytes always */
#[derive(Debug, Default)]
pub struct PatchBudget {
    pub kept: u64,
}

impl PatchBudget {
    pub fn settle(&mut self, text: Option<String>, bytes: u64, binary: bool) -> DiffPatch {
        if binary {
            return DiffPatch::Binary;
        }

        /* decoding invalid bytes can grow the text past what git printed */
        let size = text
            .as_ref()
            .map_or(bytes, |text| bytes.max(text.len() as u64));
        let fits =
            size <= DIFF_FILE_PATCH_CAP_BYTES && self.kept + size <= DIFF_TOTAL_PATCH_CAP_BYTES;

        match text {
            Some(text) if fits => {
                self.kept += size;

                DiffPatch::Text { text }
            }
            _ => DiffPatch::TooLarge { bytes: size },
        }
    }
}

/* an untracked file as an all-added patch */
pub fn added_patch(content: &[u8]) -> Option<(String, u32)> {
    let probe = &content[..content.len().min(8000)];

    if probe.contains(&0) {
        return None;
    }

    let text = String::from_utf8_lossy(content);
    let lines: Vec<&str> = text.lines().collect();
    let count = u32::try_from(lines.len()).unwrap_or(u32::MAX);

    if lines.is_empty() {
        return Some((String::new(), 0));
    }

    let mut patch = format!("@@ -0,0 +1,{count} @@\n");

    for line in lines {
        patch.push('+');
        patch.push_str(line);
        patch.push('\n');
    }

    Some((patch, count))
}

#[cfg(test)]
mod tests {
    use markhor_contract::git::{DIFF_FILE_PATCH_CAP_BYTES, DiffFileStatus, DiffPatch};

    use super::{PatchBudget, added_patch, parse_name_status, parse_numstat};

    #[test]
    fn name_status_reads_renames_and_plain_changes() {
        let parsed = parse_name_status("M\0src/a.rs\0R087\0old.json\0new.json\0D\0gone\0");

        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[1].status, DiffFileStatus::Renamed);
        assert_eq!(parsed[1].old_path.as_deref(), Some("old.json"));
        assert_eq!(parsed[1].path, "new.json");
        assert_eq!(parsed[2].status, DiffFileStatus::Deleted);
    }

    #[test]
    fn numstat_reads_binary_and_renamed_records() {
        let parsed = parse_numstat("1\t2\tsrc/a.rs\0-\t-\tlogo.png\x000\t0\t\0old\0new\0");

        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed["src/a.rs"], Some((1, 2)));
        assert_eq!(parsed["logo.png"], None);
        assert_eq!(parsed["new"], Some((0, 0)));
    }

    #[test]
    fn budget_marks_big_patches_too_large() {
        let mut budget = PatchBudget::default();
        let big = DIFF_FILE_PATCH_CAP_BYTES + 1;

        assert_eq!(
            budget.settle(None, big, false),
            DiffPatch::TooLarge { bytes: big }
        );
        assert_eq!(
            budget.settle(Some("x".into()), 1, false),
            DiffPatch::Text { text: "x".into() }
        );
        assert_eq!(budget.settle(Some("x".into()), 1, true), DiffPatch::Binary);
        assert_eq!(budget.kept, 1);
    }

    #[test]
    fn decoded_text_is_what_the_caps_measure() {
        let mut budget = PatchBudget::default();
        let raw = DIFF_FILE_PATCH_CAP_BYTES / 2;
        let grown = "\u{FFFD}".repeat(raw as usize);

        assert!(matches!(
            budget.settle(Some(grown), raw, false),
            DiffPatch::TooLarge { .. }
        ));
        assert_eq!(budget.kept, 0);
    }

    #[test]
    fn added_patch_spots_binary_content() {
        assert_eq!(
            added_patch(b"a\nb\n").unwrap(),
            ("@@ -0,0 +1,2 @@\n+a\n+b\n".to_owned(), 2)
        );
        assert!(added_patch(b"\x89PNG\0\0").is_none());
    }
}
