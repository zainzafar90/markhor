use std::path::PathBuf;

use crate::maintenance::service_run::Cmd;

pub const LABEL: &str = "local.markhor";
pub const UNIT: &str = "markhor.service";
pub const MACOS_INSTALLER: &str = "deploy/macos/install.sh";
pub const LINUX_INSTALLER: &str = "deploy/linux/install.sh";

pub enum Manager {
    Launchd { uid: u32, home: PathBuf },
    Systemd,
}

fn cmd(program: &'static str, args: &[&str]) -> Cmd {
    Cmd {
        program,
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
    }
}

fn launchctl(args: &[&str]) -> Cmd {
    cmd("launchctl", args)
}

pub fn systemctl(verb: &str) -> Cmd {
    cmd("systemctl", &["--user", verb, UNIT])
}

pub fn domain(uid: u32) -> String {
    format!("gui/{uid}")
}

pub fn target(uid: u32) -> String {
    format!("{}/{LABEL}", domain(uid))
}

pub fn plist_path(home: &std::path::Path) -> PathBuf {
    home.join("Library/LaunchAgents")
        .join(format!("{LABEL}.plist"))
}

pub fn print_cmd(uid: u32) -> Cmd {
    launchctl(&["print", &target(uid)])
}

pub fn bootout_cmd(uid: u32) -> Cmd {
    launchctl(&["bootout", &target(uid)])
}

pub fn bootstrap_cmd(uid: u32, home: &std::path::Path) -> Cmd {
    launchctl(&[
        "bootstrap",
        &domain(uid),
        &plist_path(home).display().to_string(),
    ])
}

pub fn kickstart_cmd(uid: u32) -> Cmd {
    launchctl(&["kickstart", &target(uid)])
}

pub fn restart_cmd(uid: u32) -> Cmd {
    launchctl(&["kickstart", "-k", &target(uid)])
}

/* state line only; never the full dump */
pub fn launchd_state(print_output: &str) -> String {
    print_output
        .lines()
        .find_map(|line| line.trim().strip_prefix("state = "))
        .map_or_else(|| "unknown".to_owned(), |state| state.trim().to_owned())
}

pub fn unit_path(home: &std::path::Path) -> PathBuf {
    home.join(".config/systemd/user").join(UNIT)
}

pub fn disable_now_cmd() -> Cmd {
    cmd("systemctl", &["--user", "disable", "--now", UNIT])
}

pub fn daemon_reload_cmd() -> Cmd {
    cmd("systemctl", &["--user", "daemon-reload"])
}
