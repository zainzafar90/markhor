use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::checkpoint::store::tree_size;
use crate::maintenance::disk::free_bytes;
use crate::maintenance::status::store_bytes;
use crate::update::rollback_destinations::{SYSTEM_APPS, installer_writes, nearest_existing};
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

type Write = (u64, PathBuf, u64);
type MeasuredWrites = Result<Vec<(PathBuf, u64)>, String>;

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

fn this_install(update_dir: &Path) -> Result<(u64, u64), String> {
    let (data_dir, exe) = paths(update_dir)?;

    Ok((size_of(&exe)?, store_bytes(&data_dir)?))
}

fn checked(measured: Result<Vec<(PathBuf, u64)>, String>) -> Result<(), String> {
    let checks = measured
        .and_then(|needs| {
            needs
                .into_iter()
                .map(|(dir, needed)| Ok((free_bytes(&dir)?, needed)))
                .collect::<Result<Vec<_>, String>>()
        })
        .map_err(|error| format!("Could not check free disk ({error}); nothing was installed"))?;

    checks
        .into_iter()
        .try_for_each(|(free, needed)| check_space(free, needed))
}

/* before the download */
pub fn preflight(update_dir: &Path) -> Result<(), String> {
    checked(
        this_install(update_dir).map(|(binary, database)| {
            vec![(update_dir.to_path_buf(), space_needed(binary, database))]
        }),
    )
}

/* the rollback copy and each installer write */
fn writes_after_unpack(update_dir: &Path, package: &Path, home: &Path) -> MeasuredWrites {
    let (binary, database) = this_install(update_dir)?;
    let kept = binary.saturating_add(database).saturating_add(HEADROOM);
    let mut rest = Vec::new();

    for (incoming, dir) in installer_writes(home, package, Path::new(SYSTEM_APPS)) {
        let dir = nearest_existing(&dir).to_path_buf();
        let bytes = match incoming.is_dir() {
            true => tree_size(&incoming),
            false => size_of(&incoming)?,
        };

        rest.push((device(&dir)?, dir, bytes));
    }

    let first = (device(update_dir)?, update_dir.to_path_buf(), kept);

    Ok(per_filesystem(first, rest))
}

/* after unpacking: incoming sizes are known */
pub fn copies_fit(update_dir: &Path, package: &Path) -> Result<(), String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_owned());

    checked(home.and_then(|home| writes_after_unpack(update_dir, package, &home)))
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
    fn an_absent_destination_is_measured_with_the_incoming_copy() {
        let home = tempfile::tempdir().unwrap();
        let home = fs::canonicalize(home.path()).unwrap();
        let web = home.join("package/markhor/web");
        let update_dir = home.join("data/update");

        fs::create_dir_all(web.join("assets")).unwrap();
        fs::create_dir_all(&update_dir).unwrap();
        fs::write(web.join("index.html"), b"12345").unwrap();
        fs::write(web.join("assets/app.js"), b"123").unwrap();
        fs::write(home.join("package/markhor/markhor"), b"12").unwrap();

        let writes = writes_after_unpack(&update_dir, &home.join("package"), &home).unwrap();
        let (binary, database) = this_install(&update_dir).unwrap();

        assert_eq!(writes, [(update_dir, binary + database + HEADROOM + 2 + 8)]);
    }
}
