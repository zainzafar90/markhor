use std::io;
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::io::unix::AsyncFd;

use crate::process::stop::signal_group;
use crate::terminal::end::attached_groups_now;
use crate::terminal::pty_open::winsize;
pub use crate::terminal::pty_open::{Launch, open_pty};

const WRITE_DEADLINE: Duration = Duration::from_secs(2);

/* shell leads its own session and process group */
pub struct Pty {
    pub(super) master: AsyncFd<OwnedFd>,
    /* set once shell and jobs are confirmed gone */
    pub(super) ended: AtomicBool,
    pub group: u32,
    /* name as ps -t takes it, without /dev/ */
    pub tty: String,
}

#[derive(Debug)]
pub enum WriteError {
    Stalled,
    Io(io::Error),
}

impl Pty {
    /* Ok(0) or an error means shell side closed */
    pub async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let mut ready = self.master.readable().await?;
            let result = ready.try_io(|fd| {
                /* SAFETY: buffer is valid for its length */
                let count =
                    unsafe { libc::read(fd.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) };

                usize::try_from(count).map_err(|_| io::Error::last_os_error())
            });

            if let Ok(result) = result {
                return result;
            }
        }
    }

    #[cfg(test)]
    pub async fn write_all(&self, bytes: &[u8]) -> Result<(), WriteError> {
        self.write_counted(bytes, |_| {}).await
    }

    /* partial progress reported before a cancel can land */
    pub async fn write_counted(
        &self,
        bytes: &[u8],
        mut took: impl FnMut(usize),
    ) -> Result<(), WriteError> {
        match tokio::time::timeout(WRITE_DEADLINE, self.write_loop(bytes, &mut took)).await {
            Ok(result) => result.map_err(WriteError::Io),
            Err(_) => Err(WriteError::Stalled),
        }
    }

    async fn write_loop(&self, bytes: &[u8], took: &mut impl FnMut(usize)) -> io::Result<()> {
        let mut bytes = bytes;

        while !bytes.is_empty() {
            let mut ready = self.master.writable().await?;
            let result = ready.try_io(|fd| {
                /* SAFETY: bytes is valid for its length */
                let count =
                    unsafe { libc::write(fd.as_raw_fd(), bytes.as_ptr().cast(), bytes.len()) };

                usize::try_from(count).map_err(|_| io::Error::last_os_error())
            });

            if let Ok(count) = result {
                let count = count?;

                if count < bytes.len() {
                    took(count);
                }

                bytes = &bytes[count..];
            }
        }

        Ok(())
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        let size = winsize(cols, rows);

        /* SAFETY: size outlives the call */
        let result = unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ as _, &size) };

        if result < 0 {
            return Err(format!("cannot resize: {}", io::Error::last_os_error()));
        }

        Ok(())
    }

    /* something other than the shell holds the foreground */
    pub fn is_busy(&self) -> Result<bool, String> {
        /* SAFETY: a query on the master we own */
        let foreground = unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) };

        if foreground < 0 {
            return Err(format!(
                "cannot read the foreground: {}",
                io::Error::last_os_error()
            ));
        }

        Ok(i64::from(foreground) != i64::from(self.group))
    }

    /* Ok(false): shell holds the foreground, nothing to redraw */
    pub fn nudge_foreground(&self) -> Result<bool, String> {
        /* SAFETY: a query on the master we own */
        let foreground = unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) };

        if foreground < 0 {
            return Err(format!(
                "cannot read the foreground: {}",
                io::Error::last_os_error()
            ));
        }

        if i64::from(foreground) == i64::from(self.group) {
            return Ok(false);
        }

        signal_group(foreground, libc::SIGWINCH)
    }

    /* last resort when nothing awaits the grace */
    pub fn kill_group_now(&self) {
        let Ok(pgid) = libc::pid_t::try_from(self.group) else {
            return;
        };

        if let Err(error) = signal_group(pgid, libc::SIGKILL) {
            tracing::warn!(group = self.group, %error, "terminal group not killed");
        }
    }
}

impl Pty {
    pub fn mark_ended(&self) {
        self.ended.store(true, Ordering::Relaxed);
    }
}

/* Child doesn't kill the shell; jobs still listed */
impl Drop for Pty {
    fn drop(&mut self) {
        if self.ended.load(Ordering::Relaxed) {
            return;
        }

        let jobs = attached_groups_now(&self.tty).unwrap_or_else(|error| {
            tracing::warn!(group = self.group, %error, "terminal jobs not listed on drop");

            Vec::new()
        });

        for pgid in jobs
            .into_iter()
            .filter_map(|g| libc::pid_t::try_from(g).ok())
        {
            if let Err(error) = signal_group(pgid, libc::SIGKILL) {
                tracing::warn!(pgid, %error, "terminal job group not killed on drop");
            }
        }

        self.kill_group_now();
    }
}

#[cfg(test)]
#[path = "terminal-pty-tests.rs"]
mod tests;
