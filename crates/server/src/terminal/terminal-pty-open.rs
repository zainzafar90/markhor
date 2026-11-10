use std::ffi::{CStr, OsString};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::AtomicBool;

use tokio::io::unix::AsyncFd;
use tokio::process::{Child, Command};

use crate::terminal::pty::Pty;

pub struct Launch {
    pub shell: PathBuf,
    pub args: Vec<OsString>,
    pub folder: PathBuf,
    pub env: Vec<(OsString, OsString)>,
    /* resolved secrets masked in output */
    pub hidden: Vec<String>,
    pub cols: u16,
    pub rows: u16,
}

pub fn open_pty(launch: Launch) -> Result<(Pty, Child), String> {
    if !launch.folder.is_dir() {
        return Err(format!(
            "the folder {} does not exist",
            launch.folder.display()
        ));
    }

    let (master, slave, tty) = open_pair(launch.cols, launch.rows)?;
    let mut child = spawn_shell(&launch, &slave)?;
    let group = child
        .id()
        .ok_or_else(|| "the shell exited before it started".to_owned())?;

    drop(slave);

    /* SAFETY: OwnedFd keeps its descriptor open and unchanged */
    let registered = unsafe { AsyncFd::register(master) };
    let master = match registered {
        Ok(master) => master,
        Err(error) => {
            if let Err(kill) = child.start_kill() {
                tracing::error!(%kill, "shell not stopped after a failed pty setup");
            }

            return Err(format!("cannot watch the pty: {}", error.into_parts().1));
        }
    };

    let ended = AtomicBool::new(false);

    Ok((
        Pty {
            master,
            ended,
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
        .args(&launch.args)
        .current_dir(&launch.folder)
        .env_clear()
        .envs(launch.env.iter().map(|(name, value)| (name, value)))
        .stdin(dup().map_err(stdio)?)
        .stdout(dup().map_err(stdio)?)
        .stderr(dup().map_err(stdio)?);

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

    /* SAFETY: live local pointers; fds set on success */
    let opened = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            name.as_mut_ptr(),
            std::ptr::null_mut(),
            &raw mut size,
        )
    };

    if opened != 0 {
        return Err(format!("cannot open a pty: {}", io::Error::last_os_error()));
    }

    /* SAFETY: openpty returned two fresh descriptors we own */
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
        return Err(format!(
            "cannot set up the pty: {}",
            io::Error::last_os_error()
        ));
    }

    Ok(())
}

pub fn winsize(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}
