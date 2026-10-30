use std::path::Path;
use std::process::Command;

use markhor_contract::git::DIFF_FILE_PATCH_CAP_BYTES;

use super::{read_sections, stream_patches};

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap();

    assert!(done.success(), "git {args:?}");
}

#[tokio::test]
async fn user_prefix_settings_do_not_hide_a_changed_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    git(root, &["init", "-q"]);
    std::fs::write(root.join("a.txt"), "one\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "first"]);
    std::fs::write(root.join("a.txt"), "two\n").unwrap();

    for setting in ["diff.noprefix", "diff.mnemonicPrefix"] {
        git(root, &["config", setting, "true"]);
    }

    let sections = stream_patches(root, "HEAD", 10).await.unwrap();

    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].path, "a.txt");
}

#[tokio::test]
async fn a_rename_target_keeps_its_trailing_space() {
    let text = "diff --git a/report b/report\n@@ -1 +1 @@\n-a\n+b\n\
                diff --git a/old b/report \nrename from old\nrename to report \n@@ -1 +1 @@\n-c\n+d\n";
    let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();
    let paths: Vec<&str> = sections.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, ["report", "report "]);
}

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

#[tokio::test]
async fn a_line_past_the_patch_cap_is_counted_not_held() {
    let long = DIFF_FILE_PATCH_CAP_BYTES as usize * 3;
    let text = format!("diff --git a/x b/x\n@@ -1 +1 @@\n+{}\n", "a".repeat(long));
    let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();

    assert_eq!(sections[0].text, None);
    assert_eq!(sections[0].bytes, ("@@ -1 +1 @@\n".len() + long + 2) as u64);
}

#[tokio::test]
async fn text_past_the_shared_budget_is_dropped_while_reading() {
    let body = "a".repeat(200_000);
    let text: String = (0..12)
        .map(|at| format!("diff --git a/f{at} b/f{at}\n@@ -1 +1 @@\n+{body}\n"))
        .collect();
    let (sections, _) = read_sections(text.as_bytes(), 20).await.unwrap();
    let held = sections
        .iter()
        .filter(|section| section.text.is_some())
        .count();

    assert_eq!(held, 10);
    assert!(sections[11].bytes > 200_000, "dropped text still counts");
}
