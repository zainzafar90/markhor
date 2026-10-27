/* roots are canonical in production; a temp folder may sit behind a link */
pub fn real_tempdir() -> tempfile::TempDir {
    let base = std::fs::canonicalize(std::env::temp_dir()).unwrap();

    tempfile::tempdir_in(base).unwrap()
}
