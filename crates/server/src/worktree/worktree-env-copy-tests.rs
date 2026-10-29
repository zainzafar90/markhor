use super::*;

#[test]
fn copies_plain_files_and_skips_symlinks_and_big_ones() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("p");
    let folder = dir.path().join("f");

    std::fs::create_dir_all(&project).unwrap();
    std::fs::create_dir_all(&folder).unwrap();

    let project = std::fs::canonicalize(project).unwrap();
    let folder = std::fs::canonicalize(folder).unwrap();

    std::fs::write(project.join(".env"), "A=1\n").unwrap();
    std::fs::write(project.join(".env.local"), "B=2\n").unwrap();
    std::fs::write(project.join("big.env"), vec![0u8; 2 * 1024 * 1024]).unwrap();
    std::fs::write(dir.path().join("secret"), "x").unwrap();
    std::os::unix::fs::symlink(dir.path().join("secret"), project.join(".env.link")).unwrap();

    let paths = vec![".env*".to_owned(), "big.env".to_owned()];
    let report = copy_env_files(&project, &folder, &paths);

    assert_eq!(report.copied, vec![".env", ".env.local"]);
    assert_eq!(report.skipped.len(), 2);
    assert!(!folder.join(".env.link").exists());
    assert!(!folder.join("big.env").exists());
}

#[test]
fn copy_paths_must_stay_relative() {
    assert!(require_copy_paths(&[".env".to_owned()]).is_ok());
    assert!(require_copy_paths(&["../x".to_owned()]).is_err());
    assert!(require_copy_paths(&["/etc/passwd".to_owned()]).is_err());
}
