use std::ffi::{CStr, OsString};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::unix::AsyncFd;
use tokio::process::{Child, Command};

use crate::process::stop::signal_group;

const WRITE_DEADLINE: Duration = Duration::from_secs(2);

pub struct Launch {
    pub shell: PathBuf,
    pub folder: PathBuf,
    pub env: Vec<(OsString, OsString)>,
    pub cols: u16,
    pub rows: u16,
}

/* the shell leads its own session and process group */
pub struct Pty {
    master: AsyncFd<OwnedFd>,
    pub group: u32,
    /* name as ps -t takes it, without /dev/ */
    pub tty: String,
}

#[derive(Debug)]
pub enum WriteError {
    /* the shell is not reading; nothing was queued */
    Stalled,
    Io(io::Error),
}

pub fn open_pty(launch: Launch) -> Result<(Pty, Child), String> {
    if !launch.folder.is_dir() {
        return Err(format!(
            "the folder {} does not exist",
            launch.folder.display()
        ));
    }

    let (master, slave, tty) = open_pair(launch.cols, launch.rows)?;
    let child = spawn_shell(&launch, &slave)?;
    let group = child
        .id()
        .ok_or_else(|| "the shell exited before it started".to_owned())?;

    drop(slave);

    /* SAFETY: OwnedFd keeps its descriptor open and unchanged */
    let master = unsafe { AsyncFd::register(master) }
        .map_err(|error| format!("cannot watch the pty: {}", error.into_parts().1))?;

    Ok((
        Pty {
            master,
            group,
            tty,
        },
        child,
    ))
}

fn spawn_shell(launch: &Launch, slave: &OwnedFd) -> Result<Child, String> {
    let dup = || slave.try_clone().map(Stdio::from);
    let stdio = |error: io::Error| format!("cannot share the pty: {error}");
    let mut command = Command::new(&launch.shell);

    command
        .arg("-l")
        .current_dir(&launch.folder)
        .env_clear()
        .envs(launch.env.iter().map(|(name, value)| (name, value)))
        .stdin(dup().map_err(stdio)?)
        .stdout(dup().map_err(stdio)?)
        .stderr(dup().map_err(stdio)?)
        .kill_on_drop(true);

    /* SAFETY: setsid and ioctl are async-signal-safe */
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(io::Error::last_os_error());
            }

            if libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(io::Error::last_os_error());
            }

            Ok(())
        });
    }

    command
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", launch.shell.display()))
}

fn open_pair(cols: u16, rows: u16) -> Result<(OwnedFd, OwnedFd, String), String> {
    let (mut master, mut slave) = (-1, -1);
    let mut name = [0 as libc::c_char; 128];
    let mut size = winsize(cols, rows);

    /* SAFETY: every pointer is a live local; fds are set on success */
    let opened = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            name.as_mut_ptr(),
            std::ptr::null_mut(),
            &mut size,
        )
    };

    if opened != 0 {
        return Err(format!("cannot open a pty: {}", io::Error::last_os_error()));
    }

    /* SAFETY: openpty returned two fresh descriptors we now own */
    let (master, slave) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };

    set_flags(&master, true)?;
    set_flags(&slave, false)?;

    /* SAFETY: openpty wrote a NUL-terminated name */
    let path = unsafe { CStr::from_ptr(name.as_ptr()) }.to_string_lossy();
    let tty = path.strip_prefix("/dev/").unwrap_or(&path).to_owned();

    Ok((master, slave, tty))
}

/* close-on-exec keeps the shell's children off the master */
fn set_flags(fd: &OwnedFd, nonblocking: bool) -> Result<(), String> {
    let raw = fd.as_raw_fd();

    /* SAFETY: fcntl on a descriptor we own */
    let result = unsafe {
        let status = libc::fcntl(raw, libc::F_GETFL);
        let closed = libc::fcntl(raw, libc::F_SETFD, libc::FD_CLOEXEC);
        let wanted = if nonblocking {
            status | libc::O_NONBLOCK
        } else {
            status
        };

        if status < 0 || closed < 0 {
            -1
        } else {
            libc::fcntl(raw, libc::F_SETFL, wanted)
        }
    };

    if result < 0 {
        return Err(format!("cannot set up the pty: {}", io::Error::last_os_error()));
    }

    Ok(())
}

fn winsize(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

impl Pty {
    /* Ok(0) or an error means the shell side is closed */
    pub async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let mut ready = self.master.readable().await?;
            let result = ready.try_io(|fd| {
                /* SAFETY: buffer is valid for its length */
                let count = unsafe {
                    libc::read(fd.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len())
                };

                usize::try_from(count).map_err(|_| io::Error::last_os_error())
            });

            if let Ok(result) = result {
                return result;
            }
        }
    }

    pub async fn write_all(&self, bytes: &[u8]) -> Result<(), WriteError> {
        match tokio::time::timeout(WRITE_DEADLINE, self.write_loop(bytes)).await {
            Ok(result) => result.map_err(WriteError::Io),
            Err(_) => Err(WriteError::Stalled),
        }
    }

    async fn write_loop(&self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            let mut ready = self.master.writable().await?;
            let result = ready.try_io(|fd| {
                /* SAFETY: bytes is valid for its length */
                let count =
                    unsafe { libc::write(fd.as_raw_fd(), bytes.as_ptr().cast(), bytes.len()) };

                usize::try_from(count).map_err(|_| io::Error::last_os_error())
            });

            if let Ok(written) = result {
                bytes = &bytes[written?..];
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

    /* the last resort when nothing waits for the grace */
    pub fn kill_group_now(&self) {
        let Ok(pgid) = libc::pid_t::try_from(self.group) else {
            return;
        };

        if let Err(error) = signal_group(pgid, libc::SIGKILL) {
            tracing::warn!(group = self.group, %error, "terminal group not killed");
        }
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        self.kill_group_now();
    }
}

#[cfg(test)]
#[path = "terminal-pty-tests.rs"]
mod tests;
