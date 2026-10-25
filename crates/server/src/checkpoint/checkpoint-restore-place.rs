use std::ffi::OsStr;
use std::fs::{File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};
use std::path::Path;

use uuid::Uuid;

use crate::checkpoint::restore_tree::Entry;

pub fn place(target: &Path, content: &[u8], entry: &Entry) -> io::Result<()> {
    let known = access_mode(target, entry)?;
    let temp = target.with_file_name(format!(".zenro-restore-{}", Uuid::now_v7()));

    if entry.mode == "120000" {
        symlink(OsStr::from_bytes(content), &temp)?;
    } else {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(known.map_or_else(|| created_mode(entry), |_| 0o600))
            .custom_flags(libc::O_NOFOLLOW)
            .open(&temp)?;

        if let Err(error) = fill(file, content, known) {
            return cleanup(&temp, error);
        }
    }

    match std::fs::rename(&temp, target) {
        Ok(()) => Ok(()),
        Err(error) => cleanup(&temp, error),
    }
}

/* umask applied at create; content written while private */
fn fill(mut file: File, content: &[u8], known: Option<u32>) -> io::Result<()> {
    let access = match known {
        Some(mode) => mode,
        None => file.metadata()?.permissions().mode() & 0o7777,
    };

    file.set_permissions(Permissions::from_mode(0o600))?;
    file.write_all(content)?;
    file.set_permissions(Permissions::from_mode(access))
}

fn created_mode(entry: &Entry) -> u32 {
    if entry.mode == "100755" { 0o777 } else { 0o666 }
}

fn access_mode(target: &Path, entry: &Entry) -> io::Result<Option<u32>> {
    if let Some(mode) = entry.access_mode {
        return Ok(Some(mode));
    }

    match std::fs::symlink_metadata(target) {
        Ok(meta) if meta.is_file() => Ok(Some(meta.permissions().mode() & 0o7777)),
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(None),
    }
}

fn cleanup(temp: &Path, original: io::Error) -> io::Result<()> {
    match std::fs::remove_file(temp) {
        Ok(()) => Err(original),
        Err(cleanup) => Err(io::Error::other(format!(
            "restore failed: {original}; scratch cleanup failed: {cleanup}"
        ))),
    }
}
