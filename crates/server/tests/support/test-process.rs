pub fn alive(pid: libc::pid_t) -> bool {
    /* signal zero observes our test process */
    if unsafe { libc::kill(pid, 0) } != 0 {
        let error = std::io::Error::last_os_error();

        let mut gone = error.raw_os_error() == Some(libc::ESRCH);

        if cfg!(target_os = "macos") {
            gone |= error.raw_os_error() == Some(libc::EPERM);
        }

        assert!(gone, "cannot observe test process {pid}: {error}");

        return false;
    }

    #[cfg(target_os = "linux")]
    {
        let stat = match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => stat,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return false,
            Err(error) => panic!("cannot observe test process {pid}: {error}"),
        };
        let (_, fields) = stat.rsplit_once(')').expect("process stat name");
        let state = fields
            .split_whitespace()
            .next()
            .expect("process stat state");

        !matches!(state, "Z" | "X")
    }

    #[cfg(not(target_os = "linux"))]
    true
}
