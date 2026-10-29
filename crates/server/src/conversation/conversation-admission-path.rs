use std::path::Path;

pub fn admission_path(requested: Option<&str>, scratch: &Path) -> Option<String> {
    let path = requested.map_or(scratch, Path::new);

    path.is_absolute()
        .then(|| path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_cwd_reaches_transaction_validation_without_a_folder_lookup() {
        assert_eq!(
            admission_path(Some("relative/dir"), Path::new("/scratch")),
            None
        );
    }

    #[test]
    fn absolute_and_scratch_paths_keep_their_folder_locks() {
        assert_eq!(
            admission_path(Some("/repo"), Path::new("/scratch")),
            Some("/repo".into())
        );
        assert_eq!(
            admission_path(None, Path::new("/scratch")),
            Some("/scratch".into())
        );
    }
}
