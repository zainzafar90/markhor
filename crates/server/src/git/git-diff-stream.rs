use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Child;
use zenro_contract::git::DIFF_FILE_PATCH_CAP_BYTES;

use crate::git::command::{READ_STEP, Tool, ToolError, kill_group, spawn};
use crate::git::diff_header::header_path;

pub const EXCLUDE_WORKTREES: &str = ":(exclude).zenro-worktrees";

/* one file's hunks, named by its new path; text dropped past cap */
#[derive(Debug, Default)]
pub struct Section {
    pub path: String,
    pub text: Option<String>,
    pub bytes: u64,
    pub binary: bool,
}

impl Section {
    /* a typechange prints as two sections for one path */
    fn absorb(&mut self, other: Section) {
        self.bytes += other.bytes;
        self.binary |= other.binary;
        self.text = match (self.text.take(), other.text) {
            (Some(mut first), Some(second)) => {
                first.push_str(&second);

                Some(first)
            }
            _ => None,
        };
    }
}

#[derive(Default)]
struct Accumulator {
    header: String,
    rename_to: Option<String>,
    in_hunks: bool,
    overflow: bool,
    buffer: Vec<u8>,
    section: Section,
}

impl Accumulator {
    fn new(header: &[u8]) -> Self {
        Self {
            header: String::from_utf8_lossy(header).trim_end().to_owned(),
            ..Self::default()
        }
    }

    fn push(&mut self, line: &[u8]) {
        if !self.in_hunks {
            if line.starts_with(b"Binary files") || line.starts_with(b"GIT binary patch") {
                self.section.binary = true;
            }

            if let Some(to) = line.strip_prefix(b"rename to ") {
                self.rename_to = Some(String::from_utf8_lossy(to).trim_end().to_owned());
            }

            if !line.starts_with(b"@@") {
                return;
            }

            self.in_hunks = true;
        }

        self.section.bytes += line.len() as u64;

        if self.overflow {
            return;
        }

        if self.section.bytes > DIFF_FILE_PATCH_CAP_BYTES {
            self.overflow = true;
            self.buffer = Vec::new();
        } else {
            self.buffer.extend_from_slice(line);
        }
    }

    fn finish(mut self) -> std::io::Result<Section> {
        let path = header_path(&self.header, self.rename_to.as_deref()).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("cannot read the path in diff header {:?}", self.header),
            )
        })?;

        if !self.overflow {
            self.section.text = Some(String::from_utf8_lossy(&self.buffer).into_owned());
        }

        self.section.path = path;

        Ok(self.section)
    }
}

fn add(sections: &mut Vec<Section>, next: Section) {
    match sections.last_mut() {
        Some(last) if last.path == next.path => last.absorb(next),
        _ => sections.push(next),
    }
}

/* streams the work tree's diff; memory bounded by file cap */
pub async fn stream_patches(
    dir: &Path,
    base: &str,
    max_files: usize,
) -> Result<Vec<Section>, ToolError> {
    let args = [
        "diff",
        "-M",
        "--no-color",
        "--no-ext-diff",
        base,
        "--",
        ".",
        EXCLUDE_WORKTREES,
    ];

    collect_patches(spawn(Tool::Git, dir, &args)?, max_files).await
}

/* reads a spawned diff; stops it once max_files are in */
pub async fn collect_patches(
    mut child: Child,
    max_files: usize,
) -> Result<Vec<Section>, ToolError> {
    let group = child.id();
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ToolError::Failed("git diff has no stdout".to_owned()))?;
    let reading = read_sections(BufReader::new(stdout), max_files);
    let (sections, complete) = match tokio::time::timeout(READ_STEP, reading).await {
        Err(_) => {
            kill_group(group);

            return Err(ToolError::Timeout("git diff".to_owned()));
        }
        Ok(result) => result.map_err(|error| ToolError::Failed(format!("git diff: {error}")))?,
    };

    if !complete {
        kill_group(group);

        return Ok(sections);
    }

    let mut stderr = String::new();

    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr).await;
    }

    let status = tokio::time::timeout(READ_STEP, child.wait())
        .await
        .map_err(|_| ToolError::Timeout("git diff".to_owned()))?
        .map_err(|error| ToolError::Failed(format!("git diff: {error}")))?;

    if !status.success() {
        return Err(ToolError::Failed(format!(
            "git diff failed: {}",
            stderr.trim()
        )));
    }

    Ok(sections)
}

/* complete is false when it stopped at max_files */
async fn read_sections<R: AsyncBufReadExt + Unpin>(
    mut reader: R,
    max_files: usize,
) -> std::io::Result<(Vec<Section>, bool)> {
    let mut sections = Vec::new();
    let mut current: Option<Accumulator> = None;
    let mut line = Vec::new();

    loop {
        line.clear();

        if reader.read_until(b'\n', &mut line).await? == 0 {
            break;
        }

        if let Some(rest) = line.strip_prefix(b"diff --git ") {
            if let Some(done) = current.take() {
                add(&mut sections, done.finish()?);
            }

            let next = Accumulator::new(rest);
            let same_file = sections.last().map(|last| last.path.as_str())
                == header_path(&next.header, None).as_deref();

            if sections.len() == max_files && !same_file {
                return Ok((sections, false));
            }

            current = Some(next);
        } else if let Some(accumulator) = current.as_mut() {
            accumulator.push(&line);
        }
    }

    if let Some(done) = current {
        add(&mut sections, done.finish()?);
    }

    Ok((sections, true))
}

#[cfg(test)]
mod tests {
    use super::read_sections;

    #[tokio::test]
    async fn sections_split_at_each_file_and_drop_headers() {
        let text = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n\
                    diff --git a/p.png b/p.png\nBinary files a/p.png and b/p.png differ\n";
        let (sections, complete) = read_sections(text.as_bytes(), 10).await.unwrap();

        assert!(complete);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].path, "x");
        assert_eq!(sections[0].text.as_deref(), Some("@@ -1 +1 @@\n-a\n+b\n"));
        assert!(sections[1].binary);

        let (first, complete) = read_sections(text.as_bytes(), 1).await.unwrap();

        assert!(!complete);
        assert_eq!(first.len(), 1);
    }

    #[tokio::test]
    async fn a_typechange_is_one_section_with_both_halves() {
        let text = "diff --git a/f b/f\ndeleted file mode 100644\n@@ -1 +0,0 @@\n-plain\n\
                    diff --git a/f b/f\nnew file mode 120000\n@@ -0,0 +1 @@\n+elsewhere\n\
                    diff --git a/g b/g\n@@ -1 +1 @@\n-a\n+b\n";
        let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();
        let paths: Vec<&str> = sections.iter().map(|s| s.path.as_str()).collect();

        assert_eq!(paths, ["f", "g"]);
        assert_eq!(
            sections[0].text.as_deref(),
            Some("@@ -1 +0,0 @@\n-plain\n@@ -0,0 +1 @@\n+elsewhere\n")
        );

        let (capped, complete) = read_sections(text.as_bytes(), 1).await.unwrap();

        assert!(!complete);
        assert_eq!(capped[0].path, "f");
        assert!(capped[0].text.as_deref().unwrap().contains("+elsewhere"));
    }

    #[tokio::test]
    async fn a_rename_is_named_by_its_new_path() {
        let text = "diff --git a/old name b/new name\nsimilarity index 90%\n\
                    rename from old name\nrename to new name\n@@ -1 +1 @@\n-a\n+b\n";
        let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();

        assert_eq!(sections[0].path, "new name");
    }

    #[tokio::test]
    async fn an_unreadable_header_is_an_error_not_a_guess() {
        let text = "diff --git a/one b/two\n@@ -1 +1 @@\n-a\n+b\n";

        assert!(read_sections(text.as_bytes(), 10).await.is_err());
    }
}
