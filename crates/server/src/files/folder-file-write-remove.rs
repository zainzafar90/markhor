use std::ffi::OsStr;
use std::io;
use std::path::Path;

use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_path::{locate, plain_parts};
use crate::files::write_safe::{Purpose, SAVE_PREFIX};

fn is_scratch_name(name: &str) -> bool {
    [Purpose::Save, Purpose::Restore]
        .iter()
        .any(|purpose| name.starts_with(purpose.prefix()))
}

/* the tree never lists a half-finished write */
pub fn is_scratch_path(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(is_scratch_name)
}

/* remove the file, then any folders it leaves empty */
pub fn remove_file(root: &Path, relative: &str) -> io::Result<()> {
    let target = locate(root, relative, false)?;

    match target.dir.unlink(&target.name, false) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }

    let mut folders = plain_parts(relative)?;

    folders.pop();
    prune_empty(root, &folders)
}

fn is_occupied(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::ENOTEMPTY | libc::EEXIST))
}

/* deepest first; stops at the first folder still in use */
fn prune_empty(root: &Path, folders: &[&OsStr]) -> io::Result<()> {
    for depth in (1..=folders.len()).rev() {
        let mut parent = Dir::open_root(root)?;

        for part in &folders[..depth - 1] {
            parent = parent.descend(part, false)?;
        }

        match parent.unlink(folders[depth - 1], true) {
            Ok(()) => {}
            Err(error) if is_occupied(&error) => return Ok(()),
            Err(error) => {
                tracing::warn!(%error, "left an empty folder behind after a restore");

                return Ok(());
            }
        }
    }

    Ok(())
}

/* leftovers of a crashed save in this one folder */
pub fn sweep_save_scratch(dir: &Dir) -> io::Result<usize> {
    let mut removed = 0;

    for entry in std::fs::read_dir(dir.path())? {
        let name = entry?.file_name();

        if !name.to_string_lossy().starts_with(SAVE_PREFIX) {
            continue;
        }

        let loose = dir
            .facts(&name)?
            .is_some_and(|facts| matches!(facts.kind, Kind::File | Kind::Symlink));

        if loose {
            dir.unlink(&name, false)?;
            removed += 1;
        }
    }

    Ok(removed)
}
