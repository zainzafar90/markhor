#[path = "folder-file-write-entry.rs"]
mod entry;
#[path = "folder-file-pinned-command.rs"]
mod pinned_command;

use std::ffi::{CString, OsStr};
use std::fs::File;
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

pub struct Dir {
    pub(super) fd: OwnedFd,
    pub(super) path: PathBuf,
}

fn name_bytes(name: &OsStr) -> io::Result<CString> {
    CString::new(name.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a name has a NUL byte"))
}

fn checked(code: libc::c_int) -> io::Result<libc::c_int> {
    if code >= 0 {
        return Ok(code);
    }

    Err(io::Error::last_os_error())
}

fn refuse_link(error: io::Error) -> io::Error {
    match error.raw_os_error() {
        Some(libc::ELOOP | libc::ENOTDIR) => io::Error::new(
            io::ErrorKind::InvalidInput,
            "goes through a symlink or a file",
        ),
        _ => error,
    }
}

fn retrying<T>(mut call: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    loop {
        match call() {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            other => return other,
        }
    }
}

fn open_at(
    dir: BorrowedFd<'_>,
    name: &OsStr,
    flags: libc::c_int,
    mode: u32,
) -> io::Result<OwnedFd> {
    let name = name_bytes(name)?;
    let raw = retrying(|| {
        /* SAFETY: name is NUL-terminated; fd is open */
        checked(unsafe {
            libc::openat(
                dir.as_raw_fd(),
                name.as_ptr(),
                flags | libc::O_CLOEXEC | libc::O_NOFOLLOW,
                mode,
            )
        })
    })
    .map_err(refuse_link)?;

    /* SAFETY: raw is a fresh descriptor we own */
    Ok(unsafe { OwnedFd::from_raw_fd(raw) })
}

impl Dir {
    pub fn open_root(root: &Path) -> io::Result<Dir> {
        let path = std::fs::canonicalize(root)?;
        let name = CString::new(path.as_os_str().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "the root has a NUL byte"))?;
        let raw = retrying(|| {
            /* SAFETY: name is NUL-terminated; fd is open */
            checked(unsafe {
                libc::open(
                    name.as_ptr(),
                    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
                )
            })
        })?;

        Ok(Dir {
            /* SAFETY: raw is a fresh descriptor we own */
            fd: unsafe { OwnedFd::from_raw_fd(raw) },
            path,
        })
    }

    pub fn open_pinned(path: &Path) -> io::Result<Dir> {
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a pinned folder needs an absolute path",
            ));
        }

        let mut dir = Dir::open_root(Path::new("/"))?;

        for part in path.components() {
            match part {
                Component::RootDir => {}
                Component::Normal(name) => dir = dir.descend(name, false)?,
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "a pinned folder needs a plain path",
                    ));
                }
            }
        }

        Ok(dir)
    }

    /* names only; never resolved again to write */
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn descend(&self, name: &OsStr, create: bool) -> io::Result<Dir> {
        let flags = libc::O_RDONLY | libc::O_DIRECTORY;
        let path = self.path.join(name);
        let opened = match open_at(self.fd.as_fd(), name, flags, 0) {
            Err(error) if create && error.kind() == io::ErrorKind::NotFound => {
                self.make_folder(name)?;
                open_at(self.fd.as_fd(), name, flags, 0)
            }
            other => other,
        };

        Ok(Dir { fd: opened?, path })
    }

    fn make_folder(&self, name: &OsStr) -> io::Result<()> {
        let name = name_bytes(name)?;

        /* SAFETY: name is NUL-terminated; fd is open */
        match checked(unsafe { libc::mkdirat(self.fd.as_raw_fd(), name.as_ptr(), 0o777) }) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
            _ => Ok(()),
        }
    }

    /* nonblocking: a swapped FIFO cannot hang */
    pub fn open_read(&self, name: &OsStr) -> io::Result<File> {
        open_at(self.fd.as_fd(), name, libc::O_RDONLY | libc::O_NONBLOCK, 0).map(File::from)
    }

    /* the entry itself, never what a link points at */
    pub fn lstat(&self, name: &OsStr) -> io::Result<libc::stat> {
        let name = name_bytes(name)?;
        /* SAFETY: stat is plain data; zero is valid */
        let mut found: libc::stat = unsafe { std::mem::zeroed() };

        /* SAFETY: name is NUL-terminated; found is writable */
        checked(unsafe {
            libc::fstatat(
                self.fd.as_raw_fd(),
                name.as_ptr(),
                &mut found,
                libc::AT_SYMLINK_NOFOLLOW,
            )
        })?;

        Ok(found)
    }

    /* a planted link or file makes this fail */
    pub fn create_new(&self, name: &OsStr, mode: u32) -> io::Result<File> {
        let flags = libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL;

        open_at(self.fd.as_fd(), name, flags, mode).map(File::from)
    }
}
