use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::Path;

use crate::files::write_path::locate;

/* plain fsync; macOS full flush costs ~5 ms */
pub fn fsync(file: &File) -> io::Result<()> {
    /* SAFETY: fd is open while file is borrowed */
    match unsafe { libc::fsync(file.as_raw_fd()) } {
        0.. => Ok(()),
        _ => Err(io::Error::last_os_error()),
    }
}

/* the first path seen in each folder */
fn one_per_folder<'a, P: AsRef<OsStr> + ?Sized>(paths: &[&'a P]) -> Vec<&'a P> {
    let mut seen: Vec<&Path> = Vec::new();
    let mut firsts = Vec::new();

    for path in paths {
        let folder = Path::new((*path).as_ref())
            .parent()
            .unwrap_or(Path::new(""));

        if !seen.contains(&folder) {
            seen.push(folder);
            firsts.push(*path);
        }
    }

    firsts
}

/* one full flush per folder makes batch durable */
pub fn sync_folders<P: AsRef<OsStr> + ?Sized>(root: &Path, paths: &[&P]) -> io::Result<()> {
    for path in one_per_folder(paths) {
        locate(root, path, false)?.dir.sync()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::one_per_folder;

    #[test]
    fn a_batch_flushes_each_folder_once() {
        let paths = ["a.rs", "src/a.rs", "src/b.rs", "src/deep/c.rs", "b.rs"];

        assert_eq!(
            one_per_folder(&paths),
            ["a.rs", "src/a.rs", "src/deep/c.rs"]
        );
    }
}
