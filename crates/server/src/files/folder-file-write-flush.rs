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
fn one_per_folder<'a>(paths: &[&'a str]) -> Vec<&'a str> {
    let mut seen: Vec<&str> = Vec::new();
    let mut firsts = Vec::new();

    for path in paths {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);

        if !seen.contains(&folder) {
            seen.push(folder);
            firsts.push(*path);
        }
    }

    firsts
}

/* one full flush per folder makes batch durable */
pub fn sync_folders(root: &Path, paths: &[&str]) -> io::Result<()> {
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
