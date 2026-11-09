use std::process::Command;
use std::time::Duration;

use super::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();

    assert!(out.status.success(), "git {args:?}");

    String::from_utf8(out.stdout).unwrap()
}

#[tokio::test]
async fn many_files_keep_their_order_modes_and_content_through_the_batched_hashing() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().canonicalize().unwrap();

    git(root, &["init", "-q"]);

    let names: Vec<String> = (0..20).map(|at| format!("f{at:02}.txt")).collect();

    for name in &names {
        std::fs::write(root.join(name), format!("body of {name}\n")).unwrap();
    }

    std::fs::set_permissions(
        root.join("f03.txt"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    std::os::unix::fs::symlink("f00.txt", root.join("link")).unwrap();

    let mut asked = names.clone();

    asked.push("link".to_owned());
    asked.push("gone.txt".to_owned());

    let env = GitEnv::new(&root.join(".git"), root, &root.join("safety-index"));
    let deadline = Deadline::after(Duration::from_secs(30));
    let plain = Names::default();
    let saved = save_tree(&env, root, (&asked, &plain), deadline)
        .await
        .unwrap();
    let listed = git(root, &["ls-tree", "-r", &saved.tree]);
    let lines: Vec<&str> = listed.lines().collect();

    assert_eq!(lines.len(), 21, "{listed}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("100755 blob") && line.ends_with("f03.txt"))
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("120000 blob") && line.ends_with("link"))
    );

    for name in &names {
        let shown = git(root, &["show", &format!("{}:{name}", saved.tree)]);

        assert_eq!(shown, format!("body of {name}\n"));
    }

    assert_eq!(saved.modes.len(), 20);
}

#[test]
fn a_symlink_is_read_from_the_pinned_folder_not_a_swapped_path() {
    let dir = tempfile::tempdir().unwrap();
    let root = &dir.path().canonicalize().unwrap();

    std::fs::create_dir(root.join("d")).unwrap();
    std::os::unix::fs::symlink("original", root.join("d/l")).unwrap();

    let (at, _) = existing(root, "d/l").unwrap().unwrap();

    std::fs::rename(root.join("d"), root.join("moved")).unwrap();
    std::fs::create_dir(root.join("d")).unwrap();
    std::os::unix::fs::symlink("planted", root.join("d/l")).unwrap();

    assert_eq!(at.dir.read_link(&at.name).unwrap().as_bytes(), b"original");
}
