use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/* fsblkcnt_t width differs by platform */
#[allow(clippy::useless_conversion)]
pub fn free_bytes(dir: &Path) -> Result<u64, String> {
    let path = CString::new(dir.as_os_str().as_bytes())
        .map_err(|_| format!("{} has a NUL byte", dir.display()))?;
    let mut found = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
    /* SAFETY: path is NUL-terminated; found is statvfs-sized */
    let status = unsafe { libc::statvfs(path.as_ptr(), found.as_mut_ptr()) };

    if status != 0 {
        return Err(format!(
            "cannot read free space of {}: {}",
            dir.display(),
            std::io::Error::last_os_error()
        ));
    }

    /* SAFETY: statvfs returned 0 and filled the struct */
    let found = unsafe { found.assume_init() };

    Ok(u64::from(found.f_bavail).saturating_mul(found.f_frsize))
}
