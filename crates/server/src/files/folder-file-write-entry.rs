use std::ffi::{OsStr, OsString};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;

use super::{Dir, checked, name_bytes};
use crate::files::write_facts::Facts;

impl Dir {
    pub fn facts(&self, name: &OsStr) -> io::Result<Option<Facts>> {
        let name = name_bytes(name)?;
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        /* SAFETY: name is NUL-terminated; fd is open */
        let seen = checked(unsafe {
            libc::fstatat(
                self.fd.as_raw_fd(),
                name.as_ptr(),
                stat.as_mut_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        });

        match seen {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
            /* SAFETY: fstatat succeeded and filled stat */
            Ok(_) => Ok(Some(Facts::from_stat(&unsafe { stat.assume_init() }))),
        }
    }

    pub fn read_link(&self, name: &OsStr) -> io::Result<OsString> {
        let name = name_bytes(name)?;
        let mut buffer = vec![0_u8; libc::PATH_MAX as usize];
        /* SAFETY: name is NUL-terminated; buffer holds its length */
        let length = unsafe {
            libc::readlinkat(
                self.fd.as_raw_fd(),
                name.as_ptr(),
                buffer.as_mut_ptr().cast(),
                buffer.len(),
            )
        };

        if length < 0 {
            return Err(io::Error::last_os_error());
        }

        buffer.truncate(length as usize);

        Ok(OsString::from_vec(buffer))
    }

    pub fn symlink(&self, target: &OsStr, name: &OsStr) -> io::Result<()> {
        let (target, name) = (name_bytes(target)?, name_bytes(name)?);

        /* SAFETY: name is NUL-terminated; fd is open */
        checked(unsafe { libc::symlinkat(target.as_ptr(), self.fd.as_raw_fd(), name.as_ptr()) })
            .map(drop)
    }

    pub fn rename(&self, from: &OsStr, to: &OsStr) -> io::Result<()> {
        let (from, to) = (name_bytes(from)?, name_bytes(to)?);
        let fd = self.fd.as_raw_fd();

        /* SAFETY: name is NUL-terminated; fd is open */
        checked(unsafe { libc::renameat(fd, from.as_ptr(), fd, to.as_ptr()) }).map(drop)
    }

    /* fails if the target exists: never replaces */
    pub fn link_into(&self, from: &OsStr, to_dir: &Dir, to: &OsStr) -> io::Result<()> {
        let (from, to) = (name_bytes(from)?, name_bytes(to)?);

        /* SAFETY: names are NUL-terminated; fds are open */
        checked(unsafe {
            libc::linkat(
                self.fd.as_raw_fd(),
                from.as_ptr(),
                to_dir.fd.as_raw_fd(),
                to.as_ptr(),
                0,
            )
        })
        .map(drop)
    }

    pub fn unlink(&self, name: &OsStr, folder: bool) -> io::Result<()> {
        let name = name_bytes(name)?;
        let flags = if folder { libc::AT_REMOVEDIR } else { 0 };

        /* SAFETY: name is NUL-terminated; fd is open */
        checked(unsafe { libc::unlinkat(self.fd.as_raw_fd(), name.as_ptr(), flags) }).map(drop)
    }
}
