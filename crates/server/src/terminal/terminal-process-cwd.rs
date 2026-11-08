use std::io;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
pub fn process_cwd(pid: u32) -> io::Result<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd"))
}

#[cfg(target_os = "macos")]
pub fn process_cwd(pid: u32) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;

    let pid = i32::try_from(pid).map_err(io::Error::other)?;
    let mut info = std::mem::MaybeUninit::<libc::proc_vnodepathinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_vnodepathinfo>();
    /* SAFETY: info buffer is size bytes */
    let read = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            info.as_mut_ptr().cast(),
            size as i32,
        )
    };

    if read != size as i32 {
        return Err(io::Error::last_os_error());
    }

    /* SAFETY: proc_pidinfo filled the whole struct */
    let info = unsafe { info.assume_init() };
    let bytes: Vec<u8> = info
        .pvi_cdir
        .vip_path
        .iter()
        .flatten()
        .map(|byte| *byte as u8)
        .take_while(|byte| *byte != 0)
        .collect();

    if bytes.is_empty() {
        return Err(io::Error::other("shell cwd is unavailable"));
    }

    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn process_cwd(_pid: u32) -> io::Result<PathBuf> {
    Err(io::Error::other("shell cwd is unsupported"))
}

pub fn blocks_folder(cwd: io::Result<PathBuf>, folder: &Path) -> bool {
    match cwd.and_then(std::fs::canonicalize) {
        Ok(cwd) => cwd.starts_with(folder),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_shell_blocks_every_folder() {
        assert!(blocks_folder(
            process_cwd(u32::MAX),
            Path::new("/unrelated")
        ));
    }

    #[test]
    fn reads_the_real_process_directory() {
        let actual = process_cwd(std::process::id()).unwrap();

        assert_eq!(
            std::fs::canonicalize(actual).unwrap(),
            std::env::current_dir().unwrap()
        );
    }
}
