use std::path::Path;

/* None for missing or unreadable; the cause is logged once */
pub fn settings_text(path: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    if crate::managed_plist::is_plist(path) {
        return crate::managed_plist::plist_text(path);
    }

    match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            tracing::warn!(path = %path.display(), kind = ?error.kind(), "claude settings unreadable");

            None
        }
    }
}
