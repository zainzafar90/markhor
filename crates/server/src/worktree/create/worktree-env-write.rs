use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use crate::files::write_fd::Dir;
use crate::files::write_path::locate_in;

pub const MAX_FILE_BYTES: u64 = 1024 * 1024;
pub const MAX_TOTAL_BYTES: u64 = 10 * MAX_FILE_BYTES;

pub fn pin_folder(path: &Path) -> Result<Dir, String> {
    Dir::open_pinned(path).map_err(|error| error.to_string())
}

fn read_source(project: &Dir, relative: &str) -> Result<Vec<u8>, String> {
    let source = locate_in(project, relative, false).map_err(|error| error.to_string())?;
    let mut file = source
        .dir
        .open_read(&source.name)
        .map_err(|error| error.to_string())?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;

    if !metadata.is_file() {
        return Err("not a plain file".to_owned());
    }

    if metadata.len() > MAX_FILE_BYTES {
        return Err("too large".to_owned());
    }

    let mut bytes = Vec::new();

    Read::take(&mut file, MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;

    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("too large".to_owned());
    }

    Ok(bytes)
}

/* never follows a symlink: */
/* not the file, not a parent */
pub fn copy_one(
    project: &Dir,
    folder: &Dir,
    relative: &Path,
    remaining: &mut u64,
) -> Result<(), String> {
    let relative = relative.to_str().ok_or("invalid file name")?;
    let bytes = read_source(project, relative)?;

    if bytes.len() as u64 > *remaining {
        return Err("total byte limit reached".to_owned());
    }

    let target = locate_in(folder, relative, true).map_err(|error| error.to_string())?;
    let mut output: File = target
        .dir
        .create_new(&target.name, 0o600)
        .map_err(|error| error.to_string())?;

    *remaining -= bytes.len() as u64;

    if let Err(error) = output.write_all(&bytes) {
        target
            .dir
            .unlink(&target.name, false)
            .map_err(|error| error.to_string())?;

        return Err(error.to_string());
    }

    Ok(())
}
