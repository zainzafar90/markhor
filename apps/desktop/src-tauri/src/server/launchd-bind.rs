use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::server::timed::stdout_within;
use crate::shell::settings::home;

const LABEL: &str = "local.markhor";
const PLIST: &str = "Library/LaunchAgents/local.markhor.plist";
const PLUTIL_LIMIT: Duration = Duration::from_secs(2);
const DEFAULT_BIND: &str = "127.0.0.1:7420";

pub fn launchd_plist() -> Option<PathBuf> {
    let home = home()
        .map_err(|error| log::warn!("no launchd agent: {error}"))
        .ok()?;

    first_plist(&home)
}

fn first_plist(home: &Path) -> Option<PathBuf> {
    Some(home.join(PLIST)).filter(|path| path.is_file())
}

/* ProgramArguments only; env may hold secrets */
pub fn launchd_origin() -> Option<String> {
    let path = launchd_plist()?;
    let output = stdout_within(
        Command::new("/usr/bin/plutil")
            .args(["-extract", "ProgramArguments", "json", "-o", "-"])
            .arg(&path),
        PLUTIL_LIMIT,
    );

    let output = match output {
        Ok(output) => output,
        Err(error) => {
            log::warn!("plutil on {}: {error}", path.display());
            return None;
        }
    };

    match serde_json::from_slice::<Vec<String>>(&output) {
        Ok(args) => bind_origin(&args),
        Err(error) => {
            log::warn!("{} ProgramArguments is not a list: {error}", path.display());
            None
        }
    }
}

/* starts a stopped agent; running one untouched */
pub fn kickstart() -> Result<(), String> {
    let target = format!("gui/{}/{LABEL}", unsafe { libc::getuid() });

    stdout_within(
        Command::new("/bin/launchctl").args(["kickstart", &target]),
        PLUTIL_LIMIT,
    )
    .map(|_| ())
}

pub fn bind_origin(args: &[String]) -> Option<String> {
    let flag = args
        .windows(2)
        .find(|pair| pair[0] == "--bind")
        .map(|pair| pair[1].as_str());
    let inline = args.iter().find_map(|arg| arg.strip_prefix("--bind="));
    let bind: SocketAddr = flag.or(inline).unwrap_or(DEFAULT_BIND).parse().ok()?;
    let ip = match bind.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        ip => ip,
    };

    Some(format!("http://{}", SocketAddr::new(ip, bind.port())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agents_home(case: &str, plists: &[&str]) -> PathBuf {
        let home =
            std::env::temp_dir().join(format!("markhor-launchd-{}-{case}", std::process::id()));
        let agents = home.join("Library/LaunchAgents");

        std::fs::create_dir_all(&agents).unwrap();

        for plist in plists {
            std::fs::write(agents.join(plist), "").unwrap();
        }

        home
    }

    #[test]
    fn the_markhor_agent_is_found_when_present() {
        let found = agents_home("found", &["local.markhor.plist"]);
        let none = agents_home("none", &[]);

        assert!(
            first_plist(&found)
                .unwrap()
                .ends_with("local.markhor.plist")
        );
        assert!(first_plist(&none).is_none());

        for home in [found, none] {
            std::fs::remove_dir_all(home).unwrap();
        }
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| (*arg).to_owned()).collect()
    }

    #[test]
    fn finds_the_tailscale_bind() {
        let list = args(&[
            "markhor",
            "serve",
            "--bind",
            "100.88.1.2:7420",
            "--harness",
            "claude",
        ]);

        assert_eq!(
            bind_origin(&list),
            Some("http://100.88.1.2:7420".to_owned())
        );
    }

    #[test]
    fn defaults_and_unspecified_map_to_loopback() {
        assert_eq!(
            bind_origin(&args(&["markhor", "serve"])),
            Some("http://127.0.0.1:7420".to_owned())
        );
        assert_eq!(
            bind_origin(&args(&["markhor", "--bind=0.0.0.0:9000"])),
            Some("http://127.0.0.1:9000".to_owned())
        );
        assert_eq!(bind_origin(&args(&["markhor", "--bind", "nonsense"])), None);
    }
}
