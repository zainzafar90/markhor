use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use crate::server::timed::stdout_within;
use crate::shell::settings::home;

const PLIST: &str = "Library/LaunchAgents/local.markhor.plist";
const PLUTIL_LIMIT: Duration = Duration::from_secs(2);
const DEFAULT_BIND: &str = "127.0.0.1:7420";

pub fn launchd_plist() -> Option<PathBuf> {
    let path = home()
        .map_err(|error| log::warn!("no launchd agent: {error}"))
        .ok()?
        .join(PLIST);

    path.is_file().then_some(path)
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
