use std::path::Path;

pub const PREFIX: &str = ".markhor-";
pub const SUFFIX: &str = ".part";
const SCAN_CAP: usize = 1_000;
const STALE_AFTER: std::time::Duration = std::time::Duration::from_secs(3600);

/* a killed download leaves its part file behind */
pub fn is_part(name: &str) -> bool {
    name.starts_with(PREFIX) && name.ends_with(SUFFIX)
}

/* a part another live client writes stays fresh */
fn is_stale(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|age| age >= STALE_AFTER)
}

/* one bounded scan when the cache opens */
pub fn sweep(dir: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten().take(SCAN_CAP) {
        let name = entry.file_name();

        if !is_part(&name.to_string_lossy()) {
            continue;
        }

        let path = Path::new(dir).join(&name);

        if !is_stale(&path) {
            continue;
        }

        if let Err(error) = std::fs::remove_file(&path) {
            tracing::warn!(kind = ?error.kind(), "a leftover download part was not removed");
        }
    }
}

#[cfg(test)]
#[path = "cache-parts-tests.rs"]
mod tests;
