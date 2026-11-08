use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::path::PathBuf;

use crate::files::write_fd::Dir;

impl Dir {
    /* a rename survives a crash after this */
    pub fn sync(&self) -> io::Result<()> {
        self.fd.try_clone().map(File::from)?.sync_all()
    }

    pub fn bind_command(&self, command: &mut tokio::process::Command) -> io::Result<()> {
        let fd = self.fd.try_clone()?;

        /* SAFETY: closure only calls async-signal-safe fchdir */
        unsafe {
            command.pre_exec(move || {
                if libc::fchdir(fd.as_raw_fd()) != 0 {
                    return Err(io::Error::last_os_error());
                }

                Ok(())
            });
        }

        Ok(())
    }

    #[cfg(target_os = "linux")]
    pub fn current_path(&self) -> io::Result<PathBuf> {
        std::fs::read_link(format!("/proc/self/fd/{}", self.fd.as_raw_fd()))
    }

    #[cfg(target_os = "macos")]
    pub fn current_path(&self) -> io::Result<PathBuf> {
        use std::os::unix::ffi::OsStringExt;

        let mut bytes = [0u8; libc::MAXPATHLEN as usize];
        /* SAFETY: buffer holds MAXPATHLEN bytes */
        let result =
            unsafe { libc::fcntl(self.fd.as_raw_fd(), libc::F_GETPATH, bytes.as_mut_ptr()) };

        if result != 0 {
            return Err(io::Error::last_os_error());
        }

        let end = bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len());

        Ok(PathBuf::from(std::ffi::OsString::from_vec(
            bytes[..end].to_vec(),
        )))
    }
}
