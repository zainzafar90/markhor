use std::ffi::{CStr, OsString};
use std::io;
use std::os::fd::{FromRawFd, IntoRawFd, OwnedFd};
use std::os::unix::ffi::OsStringExt;
use std::ptr::NonNull;

use crate::files::write_fd::Dir;

pub struct Entries(NonNull<libc::DIR>);

impl Dir {
    pub fn entries(&self) -> io::Result<Entries> {
        let fd = self.fd.try_clone()?.into_raw_fd();
        let stream = unsafe { libc::fdopendir(fd) };

        match NonNull::new(stream) {
            Some(stream) => Ok(Entries(stream)),
            None => {
                let error = io::Error::last_os_error();

                drop(unsafe { OwnedFd::from_raw_fd(fd) });

                Err(error)
            }
        }
    }
}

fn errno() -> *mut libc::c_int {
    #[cfg(target_os = "macos")]
    return unsafe { libc::__error() };

    #[cfg(target_os = "linux")]
    return unsafe { libc::__errno_location() };
}

impl Iterator for Entries {
    type Item = io::Result<OsString>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            unsafe { *errno() = 0 };

            let entry = unsafe { libc::readdir(self.0.as_ptr()) };

            if entry.is_null() {
                return match unsafe { *errno() } {
                    0 => None,
                    _ => Some(Err(io::Error::last_os_error())),
                };
            }

            let name = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) }.to_bytes();

            if name == b"." || name == b".." {
                continue;
            }

            return Some(Ok(OsString::from_vec(name.to_vec())));
        }
    }
}

impl Drop for Entries {
    fn drop(&mut self) {
        unsafe { libc::closedir(self.0.as_ptr()) };
    }
}
