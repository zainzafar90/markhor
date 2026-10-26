use std::io;

/* None: no such process */
pub fn bsd_info(pid: u32) -> Result<Option<libc::proc_bsdinfo>, String> {
    let size = libc::c_int::try_from(std::mem::size_of::<libc::proc_bsdinfo>())
        .map_err(|error| error.to_string())?;
    let pid = libc::c_int::try_from(pid).map_err(|error| error.to_string())?;
    /* SAFETY: all-zero is a valid proc_bsdinfo */
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    /* SAFETY: info is a live buffer of exactly `size` bytes */
    let got =
        unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size) };

    if got == size {
        return Ok(Some(info));
    }

    let error = io::Error::last_os_error();

    match (got, error.raw_os_error()) {
        (0, Some(libc::ESRCH)) => Ok(None),
        _ => Err(format!("cannot read process {pid}: {error}")),
    }
}
