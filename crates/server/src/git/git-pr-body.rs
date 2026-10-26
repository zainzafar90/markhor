use std::path::Path;

use crate::git::repo::git;
use crate::op_error::OpError;

const LISTED_FILES: usize = 50;

/* the tip commit's body, else the changed files, else the title */
pub async fn pr_body(dir: &Path, base: &str, branch: &str, title: &str) -> Result<String, OpError> {
    let commit_body = git(dir, &["log", "-1", "--format=%b", branch]).await?;
    let range = format!("{base}...{branch}");
    let listed = git(dir, &["diff", "--name-only", &range]).await?;
    let files: Vec<String> = listed.lines().map(str::to_owned).collect();

    Ok(body_text(&commit_body, &files, title))
}

/* never empty */
pub fn body_text(commit_body: &str, files: &[String], title: &str) -> String {
    let body = commit_body.trim();

    if !body.is_empty() {
        return body.to_owned();
    }

    if files.is_empty() {
        return title.to_owned();
    }

    let mut lines: Vec<String> = files
        .iter()
        .take(LISTED_FILES)
        .map(|path| format!("- {path}"))
        .collect();

    if files.len() > LISTED_FILES {
        lines.push(format!("- and {} more", files.len() - LISTED_FILES));
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_commit_body_wins() {
        assert_eq!(
            body_text("\n- a.ts\n- b.ts\n", &["z".to_owned()], "T"),
            "- a.ts\n- b.ts"
        );
    }

    #[test]
    fn without_a_body_the_files_are_listed() {
        let files = vec!["a.ts".to_owned(), "b.ts".to_owned()];

        assert_eq!(body_text("  ", &files, "T"), "- a.ts\n- b.ts");
    }

    #[test]
    fn a_long_file_list_is_cut_with_a_count() {
        let files: Vec<String> = (0..LISTED_FILES + 3).map(|n| format!("f{n}")).collect();
        let text = body_text("", &files, "T");

        assert_eq!(text.lines().count(), LISTED_FILES + 1);
        assert!(text.ends_with("- and 3 more"));
    }

    #[test]
    fn nothing_to_list_falls_back_to_the_title() {
        assert_eq!(body_text("", &[], "Fix the header"), "Fix the header");
    }

    #[tokio::test]
    async fn a_failed_diff_is_not_an_empty_pr_file_list() {
        let dir = tempfile::tempdir().unwrap();

        git(dir.path(), &["init", "-q", "-b", "main"])
            .await
            .unwrap();
        git(
            dir.path(),
            &[
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@invalid",
                "commit",
                "--allow-empty",
                "-qm",
                "first",
            ],
        )
        .await
        .unwrap();

        let result = pr_body(dir.path(), "missing-base", "main", "Title").await;

        assert!(result.is_err(), "the failed diff became a title-only PR");
    }
}
