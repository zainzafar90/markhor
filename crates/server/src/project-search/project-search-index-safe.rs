use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::files::write_fd::Dir;
use crate::project_search::index_load::LoadFailed;

pub struct Stat {
    pub is_file: bool,
    pub len: u64,
    pub modified: Option<SystemTime>,
}

fn modified(found: &libc::stat) -> Option<SystemTime> {
    let nanos = u32::try_from(found.st_mtime_nsec).ok()?;

    match u64::try_from(found.st_mtime) {
        Ok(secs) => UNIX_EPOCH.checked_add(Duration::new(secs, nanos)),
        Err(_) => UNIX_EPOCH
            .checked_sub(Duration::from_secs(found.st_mtime.unsigned_abs()))?
            .checked_add(Duration::new(0, nanos)),
    }
}

/* every component opens from its parent, links refused */
pub struct Safe {
    root: PathBuf,
    base: Dir,
    last: Option<(String, Dir)>,
}

impl Safe {
    pub fn open(root: &Path) -> Result<Self, LoadFailed> {
        let base = Dir::open_root(root).map_err(|_| LoadFailed::RootGone)?;

        Ok(Self {
            root: base.path().to_path_buf(),
            base,
            last: None,
        })
    }

    pub fn fork(&self) -> Result<Self, LoadFailed> {
        Self::open(&self.root)
    }

    pub fn open_file(&mut self, rel: &str) -> Option<File> {
        let (dir, name) = self.locate(rel)?;

        dir.open_read(OsStr::new(name)).ok()
    }

    pub fn stat(&mut self, rel: &str) -> Option<Stat> {
        let (dir, name) = self.locate(rel)?;
        let found = dir.lstat(OsStr::new(name)).ok()?;

        Some(Stat {
            is_file: found.st_mode & libc::S_IFMT == libc::S_IFREG,
            len: u64::try_from(found.st_size).ok()?,
            modified: modified(&found),
        })
    }

    /* paths arrive sorted, so the last parent is reused */
    fn locate<'a>(&mut self, rel: &'a str) -> Option<(&Dir, &'a str)> {
        let (parent, name) = rel.rsplit_once('/').unwrap_or(("", rel));

        if matches!(name, "" | "." | "..") {
            return None;
        }

        Some((self.parent(parent)?, name))
    }

    fn parent(&mut self, parent: &str) -> Option<&Dir> {
        if parent.is_empty() {
            return Some(&self.base);
        }

        if self.last.as_ref().is_none_or(|(known, _)| known != parent) {
            self.last = None;

            let mut dir = None;

            for part in parent.split('/') {
                if matches!(part, "" | "." | "..") {
                    return None;
                }

                let from = dir.as_ref().unwrap_or(&self.base);

                dir = Some(from.descend(OsStr::new(part), false).ok()?);
            }

            self.last = dir.map(|dir| (parent.to_owned(), dir));
        }

        self.last.as_ref().map(|(_, dir)| dir)
    }
}
