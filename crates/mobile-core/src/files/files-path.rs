use crate::ffi::ffi_error::CoreError;

fn clean(path: &str) -> Result<String, CoreError> {
    if path.contains(['\0', '\\']) || path.starts_with('/') {
        return Err(CoreError::invalid("path must be relative"));
    }

    let mut parts = Vec::new();

    for part in path.split('/').filter(|part| !part.is_empty()) {
        if part == ".." || part == "." {
            return Err(CoreError::invalid("path must stay inside the folder"));
        }

        parts.push(part);
    }

    Ok(parts.join("/"))
}

/* empty string is the workspace root */
pub fn folder_path(path: &str) -> Result<String, CoreError> {
    clean(path)
}

pub fn file_path(path: &str) -> Result<String, CoreError> {
    let cleaned = clean(path)?;

    if cleaned.is_empty() {
        return Err(CoreError::invalid("file path is empty"));
    }

    Ok(cleaned)
}

pub fn parent_of(folder: &str) -> Option<String> {
    if folder.is_empty() {
        return None;
    }

    Some(
        folder
            .rsplit_once('/')
            .map_or("", |(parent, _)| parent)
            .to_owned(),
    )
}
