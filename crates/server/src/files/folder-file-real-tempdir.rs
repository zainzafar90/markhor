/* tests canonicalize: temp roots may sit behind links */
pub fn real_tempdir() -> tempfile::TempDir {
    let base = std::fs::canonicalize(std::env::temp_dir()).unwrap();

    tempfile::tempdir_in(base).unwrap()
}
