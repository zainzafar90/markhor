use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::checkpoint::store::tree_size;
use crate::maintenance::disk::free_bytes;
use crate::maintenance::status::store_bytes;
use crate::update::rollback_keep::paths;

const MB: u64 = 1024 * 1024;
const HEADROOM: u64 = 256 * MB;

/* archive, unpacked package, kept binary */
pub fn space_needed(binary: u64, database: u64) -> u64 {
    binary
        .saturating_mul(3)
        .saturating_add(database)
        .saturating_add(HEADROOM)
}

pub fn check_space(free: u64, needed: u64) -> Result<(), String> {
    if free >= needed {
        return Ok(());
    }

    Err(format!(
        "Not enough free disk to update: {} MB free, {} MB needed; nothing was installed",
        free / MB,
        needed.div_ceil(MB)
    ))
}

fn size_of(path: &Path) -> Result<u64, String> {
    match fs::metadata(path) {
        Ok(meta) => Ok(meta.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(format!("cannot stat {}: {error}", path.display())),
    }
}

fn device(path: &Path) -> Result<u64, String> {
    fs::metadata(path)
        .map(|meta| meta.dev())
        .map_err(|error| format!("cannot stat {}: {error}", path.display()))
}

/* both installers rewrite these beside the old */
fn installed_copies(home: &Path) -> [PathBuf; 3] {
    [
        home.join(".local/share/markhor/web"),
        home.join("Applications/Markhor.app"),
        PathBuf::from("/Applications/Markhor.app"),
    ]
}

fn copy_writes(home: &Path) -> Result<Vec<(PathBuf, u64)>, String> {
    let mut writes = Vec::new();

    for copy in installed_copies(home) {
        let found = copy
            .try_exists()
            .map_err(|error| format!("cannot stat {}: {error}", copy.display()))?;

        if found {
            let bytes = tree_size(&copy);

            writes.push((copy, bytes));
        }
    }

    Ok(writes)
}

type Write = (u64, PathBuf, u64);

/* first already has headroom; others add it once */
fn per_filesystem(first: Write, rest: Vec<Write>) -> Vec<(PathBuf, u64)> {
    let mut groups = vec![first];

    for (device, dir, bytes) in rest {
        match groups.iter_mut().find(|group| group.0 == device) {
            Some(group) => group.2 = group.2.saturating_add(bytes),
            None => groups.push((device, dir, bytes.saturating_add(HEADROOM))),
        }
    }

    groups
        .into_iter()
        .map(|(_, dir, bytes)| (dir, bytes))
        .collect()
}

/* the installer writes markhor.new beside markhor */
fn measure(update_dir: &Path, home: &Path) -> Result<Vec<(u64, u64)>, String> {
    let (data_dir, exe) = paths(update_dir)?;
    let binary = size_of(&exe)?;
    let package = space_needed(binary, store_bytes(&data_dir)?);
    let binary_dir = exe.parent().ok_or("this binary has no folder")?;
    let mut rest = vec![(device(binary_dir)?, binary_dir.to_path_buf(), binary)];

    for (copy, bytes) in copy_writes(home)? {
        rest.push((device(&copy)?, copy, bytes));
    }

    let first = (device(update_dir)?, update_dir.to_path_buf(), package);

    per_filesystem(first, rest)
        .into_iter()
        .map(|(dir, needed)| Ok((free_bytes(&dir)?, needed)))
        .collect()
}

pub fn preflight(update_dir: &Path) -> Result<(), String> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let checks = home
        .ok_or_else(|| "HOME is not set".to_owned())
        .and_then(|home| measure(update_dir, &home))
        .map_err(|error| format!("Could not check free disk ({error}); nothing was installed"))?;

    checks
        .into_iter()
        .try_for_each(|(free, needed)| check_space(free, needed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_filesystem_needs_its_writes_and_headroom_once() {
        let first = (1, PathBuf::from("update"), 500 * MB);
        let rest = vec![
            (1, PathBuf::from("bin"), 40 * MB),
            (2, PathBuf::from("web"), 10 * MB),
            (2, PathBuf::from("app"), 30 * MB),
        ];

        assert_eq!(
            per_filesystem(first, rest),
            [
                (PathBuf::from("update"), 540 * MB),
                (PathBuf::from("web"), 40 * MB + HEADROOM),
            ]
        );
    }

    #[test]
    fn the_installed_web_copy_is_measured() {
        let home = tempfile::tempdir().unwrap();
        let web = home.path().join(".local/share/markhor/web");

        fs::create_dir_all(web.join("assets")).unwrap();
        fs::write(web.join("index.html"), b"12345").unwrap();
        fs::write(web.join("assets/app.js"), b"123").unwrap();

        assert!(copy_writes(home.path()).unwrap().contains(&(web, 8)));
    }
}
