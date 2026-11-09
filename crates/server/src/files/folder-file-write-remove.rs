use std::ffi::OsStr;
use std::io;
use std::path::Path;

use uuid::Uuid;

use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_path::{duplicate, locate_in, plain_parts};
use crate::files::write_safe::{Purpose, SAVE_PREFIX};

fn is_scratch_name(name: &str) -> bool {
    [Purpose::Save, Purpose::Restore]
        .iter()
        .any(|purpose| name.starts_with(purpose.prefix()))
}

pub fn is_scratch_path(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(is_scratch_name)
}

/* already-pruned folder means deletion already done */
pub fn remove_file<R: AsRef<OsStr> + ?Sized>(root: &Path, relative: &R) -> io::Result<()> {
    let root = Dir::open_pinned(root)?;
    let target = match locate_in(&root, relative, false) {
        Ok(target) => target,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    match target.dir.unlink(&target.name, false) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }

    let mut folders = plain_parts(relative)?;

    folders.pop();
    prune_empty(&root, &folders)
}

fn is_occupied(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(libc::ENOTEMPTY | libc::EEXIST))
}

fn prune_empty(root: &Dir, folders: &[&OsStr]) -> io::Result<()> {
    for depth in (1..=folders.len()).rev() {
        let mut parent = duplicate(root)?;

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

/* our scratch is the prefix plus a uuid */
fn is_save_scratch(name: &OsStr) -> bool {
    name.to_str()
        .and_then(|name| name.strip_prefix(SAVE_PREFIX))
        .is_some_and(|rest| Uuid::try_parse(rest).is_ok())
}

pub fn sweep_save_scratch(dir: &Dir, saving: &OsStr) -> io::Result<usize> {
    let mut removed = 0;

    for entry in std::fs::read_dir(dir.path())? {
        let name = entry?.file_name();

        if name == saving || !is_save_scratch(&name) {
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
