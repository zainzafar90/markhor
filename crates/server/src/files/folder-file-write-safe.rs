use std::ffi::{OsStr, OsString};
use std::fs::Permissions;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;

use uuid::Uuid;

use crate::files::write_facts::Kind;
use crate::files::write_fd::Dir;
use crate::files::write_flush as flush;
use crate::files::write_path::Located;

#[derive(Debug, Clone, Copy)]
pub enum Purpose {
    Save,
    Restore,
}

impl Purpose {
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Save => SAVE_PREFIX,
            Self::Restore => ".markhor-restore-",
        }
    }

    /* a restore flushes its folders once, after the batch */
    const fn batched(self) -> bool {
        matches!(self, Self::Restore)
    }
}

pub const SAVE_PREFIX: &str = ".markhor-save-";

/* exact, else the replaced file's mode */
#[derive(Debug, Clone, Copy)]
pub struct Access {
    pub exact: Option<u32>,
    pub created: u32,
}

pub struct Staged<'a> {
    target: &'a Located,
    temp: OsString,
    purpose: Purpose,
    live: bool,
}

fn scratch(purpose: Purpose) -> OsString {
    OsString::from(format!("{}{}", purpose.prefix(), Uuid::now_v7()))
}

fn known_access(target: &Located, access: Access) -> io::Result<Option<u32>> {
    if access.exact.is_some() {
        return Ok(access.exact);
    }

    Ok(target
        .dir
        .facts(&target.name)?
        .filter(|facts| facts.kind == Kind::File)
        .map(|facts| facts.access))
}

/* umask applied at create; content written while private */
fn fill(
    dir: &Dir,
    temp: &OsStr,
    content: &[u8],
    known: Option<u32>,
    created: u32,
    batched: bool,
) -> io::Result<()> {
    let mut file = dir.create_new(temp, known.map_or(created, |_| 0o600))?;
    let access = match known {
        Some(mode) => mode,
        None => file.metadata()?.permissions().mode() & 0o7777,
    };

    file.set_permissions(Permissions::from_mode(0o600))?;
    file.write_all(content)?;
    file.set_permissions(Permissions::from_mode(access))?;

    if batched {
        return flush::fsync(&file);
    }

    file.sync_all()
}

impl<'a> Staged<'a> {
    pub fn file(
        target: &'a Located,
        content: &[u8],
        purpose: Purpose,
        access: Access,
    ) -> io::Result<Self> {
        let known = known_access(target, access)?;
        let staged = Self {
            target,
            temp: scratch(purpose),
            purpose,
            live: true,
        };

        match fill(
            &target.dir,
            &staged.temp,
            content,
            known,
            access.created,
            purpose.batched(),
        ) {
            Ok(()) => Ok(staged),
            Err(error) => staged.fail(error),
        }
    }

    pub fn symlink(target: &'a Located, points_to: &OsStr, purpose: Purpose) -> io::Result<Self> {
        let staged = Self {
            target,
            temp: scratch(purpose),
            purpose,
            live: true,
        };

        match target.dir.symlink(points_to, &staged.temp) {
            Ok(()) => Ok(staged),
            Err(error) => staged.fail(error),
        }
    }

    /* the rename alone changes the target */
    pub fn commit(mut self) -> io::Result<()> {
        let dir = &self.target.dir;

        let batched = self.purpose.batched();
        let placed = dir.rename(&self.temp, &self.target.name).and_then(|()| {
            if batched {
                return Ok(());
            }

            dir.sync()
        });

        match placed {
            Ok(()) => {
                self.live = false;

                Ok(())
            }
            Err(error) => self.fail(error),
        }
    }

    pub fn discard(mut self) -> io::Result<()> {
        self.remove()
    }

    fn remove(&mut self) -> io::Result<()> {
        self.live = false;

        match self.target.dir.unlink(&self.temp, false) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn fail<T>(mut self, original: io::Error) -> io::Result<T> {
        match self.remove() {
            Ok(()) => Err(original),
            Err(cleanup) => Err(io::Error::other(format!(
                "write failed: {original}; scratch cleanup failed: {cleanup}"
            ))),
        }
    }
}

impl Drop for Staged<'_> {
    fn drop(&mut self) {
        if self.live
            && let Err(error) = self.remove()
        {
            tracing::warn!(%error, "scratch file left behind after an abandoned write");
        }
    }
}
