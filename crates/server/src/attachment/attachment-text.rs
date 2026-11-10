use std::fmt;
use std::io::Read;
use std::path::Path;

/* one document; larger ones stay a saved path */
pub const MAX_INLINE_BYTES: usize = 256 * 1024;
/* all inlined documents of one message */
pub const MAX_INLINE_TOTAL: usize = 512 * 1024;

const TEXT_EXTENSIONS: [&str; 36] = [
    "txt", "md", "markdown", "csv", "tsv", "json", "jsonl", "yaml", "yml", "toml", "xml", "html",
    "css", "log", "ini", "conf", "env", "sql", "sh", "rs", "py", "js", "jsx", "ts", "tsx", "go",
    "java", "kt", "swift", "c", "h", "cpp", "rb", "php", "diff", "patch",
];

const TEXT_MIMES: [&str; 8] = [
    "application/json",
    "application/xml",
    "application/x-yaml",
    "application/yaml",
    "application/toml",
    "application/javascript",
    "application/x-sh",
    "application/sql",
];

#[derive(Debug, PartialEq, Eq)]
pub enum TextError {
    TooLarge { limit: usize },
    NotText,
    Unreadable(String),
}

impl fmt::Display for TextError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(out, "larger than {} KiB", limit / 1024),
            Self::NotText => write!(out, "not valid UTF-8 text"),
            Self::Unreadable(why) => write!(out, "unreadable: {why}"),
        }
    }
}

pub fn is_text_like(name: &str, mime: &str) -> bool {
    let base = mime.split(';').next().unwrap_or("").trim();
    let extension = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase());

    base.starts_with("text/")
        || TEXT_MIMES.contains(&base)
        || extension.is_some_and(|ext| TEXT_EXTENSIONS.contains(&ext.as_str()))
}

/* reads limit + 1 bytes at most */
pub fn read_text(path: &Path, limit: usize) -> Result<String, TextError> {
    let unreadable = |error: std::io::Error| TextError::Unreadable(error.kind().to_string());
    let file = std::fs::File::open(path).map_err(unreadable)?;
    let mut bytes = Vec::new();

    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;

    if bytes.len() > limit {
        return Err(TextError::TooLarge { limit });
    }

    let text = String::from_utf8(bytes).map_err(|_| TextError::NotText)?;

    if text.contains('\0') {
        return Err(TextError::NotText);
    }

    Ok(text)
}

pub fn inline_note(name: &str, text: &str) -> String {
    format!("[Attached file \"{name}\":]\n--- begin {name} ---\n{text}\n--- end {name} ---")
}

/* path stays; says why no text */
pub fn refused_note(name: &str, path: &Path, error: &TextError) -> String {
    format!(
        "[Attached file \"{name}\" is saved at: {} (text not inlined: {error})]",
        path.display()
    )
}

#[cfg(test)]
#[path = "attachment-text-tests.rs"]
mod tests;
