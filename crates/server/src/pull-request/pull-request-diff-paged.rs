use markhor_contract::pull_request_facts::PrFailure;
use serde::Deserialize;

use crate::git::capped::{Flow, Limits};
use crate::pull_request::diff::{Collector, DiffRead};
use crate::pull_request::gh::{GH_DEADLINE, stream};
use crate::pull_request::json::unreadable;
use crate::pull_request::repo::Scope;

const PAGED_STDOUT_CAP: usize = 16 * 1024 * 1024;
const PAGED_LINE_CAP: usize = 2 * 1024 * 1024;

#[derive(Deserialize)]
struct PagedFile {
    filename: String,
    status: String,
    #[serde(default)]
    previous_filename: Option<String>,
    #[serde(default)]
    additions: u32,
    #[serde(default)]
    deletions: u32,
    #[serde(default)]
    patch: Option<String>,
}

/* the files api, replayed as `git diff` text */
fn header_lines(file: &PagedFile) -> Vec<String> {
    let old = file.previous_filename.as_deref().unwrap_or(&file.filename);
    let mut lines = vec![format!("diff --git a/{old} b/{}", file.filename)];

    match file.status.as_str() {
        "added" => lines.push("new file mode 100644".to_owned()),
        "removed" => lines.push("deleted file mode 100644".to_owned()),
        "renamed" => {
            lines.push(format!("rename from {old}"));
            lines.push(format!("rename to {}", file.filename));
        }
        _ => {}
    }

    lines
}

fn push_file(collector: &mut Collector, file: &PagedFile) {
    for line in header_lines(file) {
        collector.push_line(line.as_bytes());
    }

    match &file.patch {
        Some(patch) => patch
            .lines()
            .for_each(|line| collector.push_line(line.as_bytes())),
        None if file.additions + file.deletions > 0 => collector.omit_patch(),
        None => {}
    }
}

/* no 20,000 line limit; github omits huge patches */
pub async fn read_paged(scope: Scope<'_>, number: u64) -> Result<DiffRead, PrFailure> {
    let path = format!("repos/{}/pulls/{number}/files", scope.repo);
    let args = ["api", "--paginate", "--jq", ".[] | tojson", &path];
    let limits = Limits {
        max_bytes: PAGED_STDOUT_CAP,
        max_line: PAGED_LINE_CAP,
        timeout: GH_DEADLINE,
    };
    let mut collector = Collector::default();
    let mut broken = None;
    let capped = stream(scope.dir, &args, limits, &mut |line| {
        match serde_json::from_slice::<PagedFile>(line) {
            Ok(file) => push_file(&mut collector, &file),
            Err(error) => {
                broken = Some(error);

                return Flow::Stop;
            }
        }

        Flow::Continue
    })
    .await?;

    match broken {
        Some(error) => Err(unreadable("paged files", error)),
        None => Ok(collector.finish(capped)),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use markhor_contract::git::{DiffFileStatus, DiffPatch};

    use super::*;

    fn read(files: &[&str]) -> DiffRead {
        let mut collector = Collector::default();

        for file in files {
            push_file(&mut collector, &serde_json::from_str(file).unwrap());
        }

        collector.finish(false)
    }

    #[test]
    fn paged_files_read_like_the_diff_they_replace() {
        let done = read(&[
            r#"{"filename":"b.ts","status":"renamed","previous_filename":"a.ts","additions":1,"deletions":1,"patch":"@@ -1 +1 @@\n-x\n+y"}"#,
            r#"{"filename":"n.ts","status":"added","additions":1,"deletions":0,"patch":"@@ -0,0 +1 @@\n+z"}"#,
        ]);

        assert_eq!(done.total, 2);
        assert_eq!(done.files[0].status, DiffFileStatus::Renamed);
        assert_eq!(done.files[0].old_path.as_deref(), Some("a.ts"));
        assert_eq!(done.files[0].path, "b.ts");
        assert_eq!(done.files[1].status, DiffFileStatus::Added);
        assert!(matches!(&done.patches[1], DiffPatch::Text { text } if text.contains("+z")));
    }

    #[test]
    fn a_file_github_gave_no_patch_for_is_too_large() {
        let done = read(&[
            r#"{"filename":"big.json","status":"modified","additions":9000,"deletions":10}"#,
        ]);

        assert!(done.files[0].too_large);
        assert!(matches!(done.patches[0], DiffPatch::TooLarge { .. }));
    }
}
