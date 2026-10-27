/* pid and start time name one; zombies: gone */
#[cfg(target_os = "linux")]
pub fn read_start_marker(pid: u32) -> Result<Option<String>, String> {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) if stat_state(&stat) == Some("Z") => Ok(None),
        Ok(stat) => stat_start_time(&stat).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read /proc/{pid}/stat: {error}")),
    }
}

/* ps lstart's text: local time, C locale */
#[cfg(target_os = "macos")]
pub fn read_start_marker(pid: u32) -> Result<Option<String>, String> {
    let Some(info) = crate::process::bsd_info::bsd_info(pid)? else {
        return Ok(None);
    };

    if info.pbi_status == libc::SZOMB {
        return Ok(None);
    }

    lstart(info.pbi_start_tvsec).map(Some)
}

/* off the async workers; a stopped read is an error */
pub async fn read_start_marker_async(pid: u32) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || read_start_marker(pid))
        .await
        .map_err(|error| format!("the process check stopped: {error}"))?
}

#[cfg(target_os = "macos")]
fn lstart(seconds: u64) -> Result<String, String> {
    let at = libc::time_t::try_from(seconds).map_err(|error| error.to_string())?;
    /* SAFETY: all-zero is a valid tm */
    let mut local: libc::tm = unsafe { std::mem::zeroed() };
    let mut text = [0_u8; 64];

    /* SAFETY: both pointers are live for the call */
    if unsafe { libc::localtime_r(&at, &mut local) }.is_null() {
        return Err(format!("cannot convert start time {seconds}"));
    }

    /* SAFETY: length passed; format NUL-terminated */
    let written =
        unsafe { libc::strftime(text.as_mut_ptr().cast(), text.len(), c"%c".as_ptr(), &local) };

    String::from_utf8(text[..written].to_vec()).map_err(|error| error.to_string())
}

/* fields after the name, which may hold spaces */
#[cfg(any(target_os = "linux", test))]
fn after_name(stat: &str) -> Result<&str, String> {
    stat.rfind(')')
        .map(|end| &stat[end + 1..])
        .ok_or_else(|| "stat line has no process name".to_owned())
}

#[cfg(any(target_os = "linux", test))]
fn stat_state(stat: &str) -> Option<&str> {
    after_name(stat).ok()?.split_whitespace().next()
}

/* field 22 */
#[cfg(any(target_os = "linux", test))]
pub fn stat_start_time(stat: &str) -> Result<String, String> {
    after_name(stat)?
        .split_whitespace()
        .nth(19)
        .map(str::to_owned)
        .ok_or_else(|| "stat line is too short".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_process_has_a_stable_marker() {
        let first = read_start_marker(std::process::id()).unwrap();

        assert!(first.is_some());
        assert_eq!(read_start_marker(std::process::id()).unwrap(), first);
    }

    #[test]
    fn an_exited_process_has_no_marker() {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();

        child.wait().unwrap();

        assert_eq!(read_start_marker(pid).unwrap(), None);
    }

    #[test]
    fn an_unreaped_zombie_has_no_marker_so_cleanup_counts_it_gone() {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();

        std::thread::sleep(std::time::Duration::from_millis(300));

        let marker = read_start_marker(pid).unwrap();

        child.wait().unwrap();
        assert_eq!(marker, None);
        assert_eq!(stat_state("7 (z) Z 1"), Some("Z"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_macos_marker_is_the_text_ps_prints_for_the_start_time() {
        let pid = std::process::id().to_string();
        let ps = std::process::Command::new("ps")
            .args(["-o", "lstart=", "-p", &pid])
            .env("LC_ALL", "C")
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&ps.stdout).trim().to_owned();

        assert_eq!(
            read_start_marker(std::process::id()).unwrap(),
            Some(printed)
        );
    }

    #[test]
    fn the_linux_start_time_is_field_22_even_with_spaces_in_the_name() {
        let stat = "4242 (my odd) name) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 \
                    987654 1000 50";

        assert_eq!(stat_start_time(stat).unwrap(), "987654");
        assert!(stat_start_time("4242 (short) S 1").is_err());
    }
}
