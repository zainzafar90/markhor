use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use zenro_contract::git::DIFF_FILE_PATCH_CAP_BYTES;

use crate::git::command::{READ_STEP, Tool, ToolError, kill_group, spawn};

pub const EXCLUDE_WORKTREES: &str = ":(exclude).zenro-worktrees";

/* one file's hunks; text dropped past the file cap */
#[derive(Debug, Default)]
pub struct Section {
    pub text: Option<String>,
    pub bytes: u64,
    pub binary: bool,
}

#[derive(Default)]
struct Accumulator {
    in_hunks: bool,
    overflow: bool,
    buffer: Vec<u8>,
    section: Section,
}

impl Accumulator {
    fn push(&mut self, line: &[u8]) {
        if !self.in_hunks {
            if line.starts_with(b"Binary files") || line.starts_with(b"GIT binary patch") {
                self.section.binary = true;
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

    fn finish(mut self) -> Section {
        if !self.overflow {
            self.section.text = Some(String::from_utf8_lossy(&self.buffer).into_owned());
        }

        self.section
    }
}

/* streams `git diff`, memory bounded by the file cap */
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
    let mut child = spawn(Tool::Git, dir, &args)?;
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

        if line.starts_with(b"diff --git ") {
            if let Some(done) = current.take() {
                sections.push(done.finish());
            }

            if sections.len() == max_files {
                return Ok((sections, false));
            }

            current = Some(Accumulator::default());
        } else if let Some(accumulator) = current.as_mut() {
            accumulator.push(&line);
        }
    }

    sections.extend(current.map(Accumulator::finish));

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
        assert_eq!(sections[0].text.as_deref(), Some("@@ -1 +1 @@\n-a\n+b\n"));
        assert!(sections[1].binary);

        let (first, complete) = read_sections(text.as_bytes(), 1).await.unwrap();

        assert!(!complete);
        assert_eq!(first.len(), 1);
    }
}
