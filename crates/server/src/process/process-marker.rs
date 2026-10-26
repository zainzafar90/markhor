/* children inherit it, so previews find their own servers */
pub use zenro_contract::agent_mcp::ORIGIN_VAR;

pub fn origin_marker(conversation: zenro_contract::ids::ConversationId) -> String {
    conversation.to_string()
}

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

#[cfg(not(target_os = "linux"))]
pub fn read_start_marker(pid: u32) -> Result<Option<String>, String> {
    let output = std::process::Command::new("ps")
        .args(["-o", "stat=", "-o", "lstart=", "-p", &pid.to_string()])
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("cannot run ps for pid {pid}: {error}"))?;
    let line = String::from_utf8_lossy(&output.stdout);
    let Some((state, marker)) = line.trim().split_once(char::is_whitespace) else {
        return Ok(None);
    };

    if !output.status.success() || state.starts_with('Z') {
        return Ok(None);
    }

    Ok(Some(marker.trim().to_owned()))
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
    fn the_origin_marker_is_the_chat_id_so_previews_find_their_own_servers() {
        let chat = zenro_contract::ids::ConversationId::new_v7();

        assert_eq!(origin_marker(chat), chat.to_string());
        assert_eq!(ORIGIN_VAR, "ZENRO_ORIGIN");
    }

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

    #[test]
    fn the_linux_start_time_is_field_22_even_with_spaces_in_the_name() {
        let stat = "4242 (my odd) name) S 1 4242 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 \
                    987654 1000 50";

        assert_eq!(stat_start_time(stat).unwrap(), "987654");
        assert!(stat_start_time("4242 (short) S 1").is_err());
    }
}
