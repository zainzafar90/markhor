#![allow(clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use super::apply_sealed;

pub(super) fn new_file(path: &str) -> String {
    format!(
        "diff --git a/{path} b/{path}\nnew file mode 100644\nindex 0000000..e69de29\n\
         --- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+x\n"
    )
}

pub(super) fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .unwrap();

    assert!(done.success(), "{args:?}");
}

pub(super) fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();

    git(dir.path(), &["init", "-q"]);

    dir
}

pub(super) fn marker(repo: &Path) -> std::path::PathBuf {
    repo.join(".git").join("markhor-applying")
}

pub(super) async fn apply(repo: &Path, text: &str) -> Result<(), crate::op_error::OpError> {
    let scratch = repo.join(".git").join("markhor-apply");

    apply_sealed(repo, &scratch, text.as_bytes().to_vec(), &marker(repo)).await
}

#[tokio::test]
async fn more_files_than_the_limit_are_refused_before_git_applies_any() {
    let repo = repo();
    let many: String = (0..5_001).map(|n| new_file(&format!("f{n}"))).collect();

    assert!(apply(repo.path(), &many).await.is_err());
    assert!(!repo.path().join("f0").exists());
    assert!(apply(repo.path(), &new_file("only")).await.is_ok());
    assert!(repo.path().join("only").exists());
}

#[tokio::test]
async fn paths_into_git_internals_or_outside_the_worktree_never_apply() {
    let repo = repo();

    for path in [".git/hooks/post-checkout", "sub/.git/config", "../escape"] {
        assert!(apply(repo.path(), &new_file(path)).await.is_err(), "{path}");
    }

    assert!(!repo.path().join(".git/hooks/post-checkout").exists());
    assert!(!repo.path().join("sub").exists());
    assert!(!repo.path().parent().unwrap().join("escape").exists());
}

#[tokio::test]
async fn a_rename_of_a_link_and_a_triple_copy_of_a_big_file_are_refused() {
    let repo = repo();
    let rename = "diff --git a/d/link b/root-link\nrename from d/link\nrename to root-link\n";
    let copies = "diff --git a/big b/c1\ncopy from big\ncopy to c1\n\
                  diff --git a/big b/c2\ncopy from big\ncopy to c2\n";

    std::fs::create_dir(repo.path().join("d")).unwrap();
    std::os::unix::fs::symlink("/outside", repo.path().join("d/link")).unwrap();
    std::fs::write(repo.path().join("big"), vec![b'x'; 1024]).unwrap();

    assert!(apply(repo.path(), rename).await.is_err());
    assert!(apply(repo.path(), copies).await.is_err());
    assert!(!repo.path().join("root-link").exists());
    assert!(!repo.path().join("c1").exists());
}

#[tokio::test]
async fn a_filter_the_target_configured_never_runs_over_the_senders_script() {
    let repo = repo();
    let dir = repo.path();
    let marker = dir.join("filter-ran");
    let script = dir.join("a-norm.sh");

    std::fs::write(&script, "#!/bin/sh\ncat\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.join("b.txt"), "one\n").unwrap();
    std::fs::write(dir.join(".gitattributes"), "*.txt filter=norm\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "base"]);
    git(
        dir,
        &[
            "config",
            "filter.norm.smudge",
            &script.display().to_string(),
        ],
    );
    git(dir, &["config", "filter.norm.clean", "cat"]);

    let patch = format!(
        "diff --git a/a-norm.sh b/a-norm.sh\n--- a/a-norm.sh\n+++ b/a-norm.sh\n\
         @@ -1,2 +1,3 @@\n #!/bin/sh\n+touch {}\n cat\n\
         diff --git a/b.txt b/b.txt\n--- a/b.txt\n+++ b/b.txt\n@@ -1 +1,2 @@\n one\n+two\n",
        marker.display()
    );

    apply(dir, &patch).await.unwrap();

    assert!(
        !marker.exists(),
        "the target's smudge filter ran the new script"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("b.txt")).unwrap(),
        "one\ntwo\n"
    );
}

fn edit_of(path: &str) -> String {
    format!(
        "diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1 +1 @@\n\
         -old\n\\ No newline at end of file\n+new\n\\ No newline at end of file\n"
    )
}

#[tokio::test]
async fn a_mode_less_edit_of_an_existing_link_is_refused() {
    let repo = repo();
    let link = repo.path().join("link");

    std::os::unix::fs::symlink("old", &link).unwrap();

    let refused = apply(repo.path(), &edit_of("link")).await.unwrap_err();

    assert!(refused.to_string().contains("edit a link"), "{refused}");
    assert_eq!(std::fs::read_link(&link).unwrap().to_str(), Some("old"));
}

#[tokio::test]
async fn small_edits_to_files_that_add_up_past_the_cap_are_refused_before_git_runs() {
    let repo = repo();
    let mut patch = String::new();

    for name in ["big1", "big2", "big3"] {
        let file = std::fs::File::create(repo.path().join(name)).unwrap();

        file.set_len(100 * 1024 * 1024).unwrap();
        patch.push_str(&edit_of(name));
    }

    let refused = apply(repo.path(), &patch).await.unwrap_err();

    assert!(refused.to_string().contains("200 MiB"), "{refused}");
}

#[tokio::test]
async fn non_utf8_numstat_paths_keep_every_byte() {
    use std::os::unix::ffi::OsStrExt;

    let repo = repo();
    let scratch = repo.path().join(".git/apply");
    let patch = edit_of("link-\\377")
        .replace("a/link-\\377", "\"a/link-\\377\"")
        .replace("b/link-\\377", "\"b/link-\\377\"");

    super::clean_git_dir(&scratch).await.unwrap();

    let paths = super::touched(repo.path(), &scratch, patch.as_bytes())
        .await
        .unwrap();

    assert_eq!(paths.len(), 1);
    assert_eq!(Path::new(&paths[0]).as_os_str().as_bytes(), b"link-\xff");
}

#[tokio::test]
async fn a_staged_only_patch_applies_with_its_empty_unstaged_section() {
    let repo = repo();
    let sealed = format!("{}\nmarkhor-unstaged\n", new_file("staged.txt"));

    apply(repo.path(), &sealed).await.unwrap();

    assert!(repo.path().join("staged.txt").exists());
}

#[test]
fn metadata_errors_other_than_missing_files_refuse_the_patch() {
    let repo = repo();

    std::fs::write(repo.path().join("file"), "old").unwrap();

    assert!(super::check_targets(repo.path(), &["file/child".into()], 0).is_err());
}
