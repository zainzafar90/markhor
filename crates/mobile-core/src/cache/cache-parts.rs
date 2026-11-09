use std::path::Path;

pub const PREFIX: &str = ".markhor-";
pub const SUFFIX: &str = ".part";
const SCAN_CAP: usize = 1_000;

/* a killed download leaves its part file behind */
pub fn is_part(name: &str) -> bool {
    name.starts_with(PREFIX) && name.ends_with(SUFFIX)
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

        if let Err(error) = std::fs::remove_file(Path::new(dir).join(&name)) {
            tracing::warn!(kind = ?error.kind(), "a leftover download part was not removed");
        }
    }
}

#[cfg(test)]
#[path = "cache-parts-tests.rs"]
mod tests;
