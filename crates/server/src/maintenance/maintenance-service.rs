use clap::{Args, Subcommand};

use crate::maintenance::doctor_check::CodedOutcome;
use crate::maintenance::service_plan::{
    LINUX_INSTALLER, MACOS_INSTALLER, Manager, bootout_cmd, bootstrap_cmd, kickstart_cmd,
    plist_path, print_cmd, restart_cmd, systemctl,
};
use crate::maintenance::service_run::{Out, Runner, run_cmd};
use crate::maintenance::service_status::status;
use crate::maintenance::service_uninstall::{ServiceUninstallArgs, uninstall};

#[derive(Debug, Args)]
pub struct ServiceStatusArgs {
    #[arg(long, help = "Print one JSON object")]
    pub json: bool,
}

#[derive(Debug, Subcommand)]
pub enum ServiceCommand {
    #[command(about = "Show whether the background service is installed and running")]
    Status(ServiceStatusArgs),
    #[command(about = "Start the installed background service")]
    Start,
    #[command(about = "Stop the background service; it stays installed")]
    Stop,
    #[command(about = "Restart the background service")]
    Restart,
    #[command(about = "Remove the background service; chats and settings are kept")]
    Uninstall(ServiceUninstallArgs),
}

pub fn current_manager() -> Result<Manager, String> {
    match (cfg!(target_os = "macos"), cfg!(target_os = "linux")) {
        (true, _) => Ok(Manager::Launchd {
            uid: current_uid(),
            home: home()?,
        }),
        (_, true) => Ok(Manager::Systemd),
        _ => Err("the service commands support macOS and Linux only".to_owned()),
    }
}

fn current_uid() -> u32 {
    /* SAFETY: getuid has no failure mode */
    unsafe { libc::getuid() }
}

fn home() -> Result<std::path::PathBuf, String> {
    std::env::var_os("HOME")
        .map(Into::into)
        .ok_or_else(|| "HOME is not set".to_owned())
}

pub fn run_service(command: ServiceCommand) -> Result<CodedOutcome, String> {
    perform(&current_manager()?, command, &run_cmd)
}

pub fn perform(
    manager: &Manager,
    command: ServiceCommand,
    run: Runner,
) -> Result<CodedOutcome, String> {
    match (manager, command) {
        (_, ServiceCommand::Status(args)) => status(manager, args.json, run),
        (_, ServiceCommand::Uninstall(args)) => uninstall(manager, &home()?, &args, run),
        (Manager::Launchd { uid, home }, command) => launchd_act(*uid, home, command, run),
        (Manager::Systemd, command) => systemd_act(command, run),
    }
}

pub fn expect_ok(out: Out, what: &str) -> Result<(), String> {
    match out.code {
        Some(0) => Ok(()),
        _ => {
            let line: String = out
                .stderr
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(200)
                .collect();

            Err(format!("{what} failed: {line}"))
        }
    }
}

fn done(text: &str) -> Result<CodedOutcome, String> {
    Ok(CodedOutcome {
        text: text.to_owned(),
        code: 0,
    })
}

fn launchd_act(
    uid: u32,
    home: &std::path::Path,
    command: ServiceCommand,
    run: Runner,
) -> Result<CodedOutcome, String> {
    let loaded = run(&print_cmd(uid))?.code == Some(0);

    match (command, loaded) {
        (ServiceCommand::Stop, false) => done("the service was not running"),
        (ServiceCommand::Stop, true) => {
            expect_ok(run(&bootout_cmd(uid))?, "launchctl bootout")?;
            done("stopped; it stays installed")
        }
        (action, true) => {
            let cmd = match action {
                ServiceCommand::Restart => restart_cmd(uid),
                _ => kickstart_cmd(uid),
            };

            expect_ok(run(&cmd)?, "launchctl kickstart")?;
            done("the service is running")
        }
        (_, false) if !plist_path(home).is_file() => Err(format!(
            "the service is not installed; run {MACOS_INSTALLER}"
        )),
        (_, false) => {
            expect_ok(run(&bootstrap_cmd(uid, home))?, "launchctl bootstrap")?;
            done("the service is running")
        }
    }
}

fn systemd_act(command: ServiceCommand, run: Runner) -> Result<CodedOutcome, String> {
    let (verb, text) = match command {
        ServiceCommand::Start => ("start", "the service is running"),
        ServiceCommand::Stop => ("stop", "stopped; it stays installed"),
        _ => ("restart", "the service is running"),
    };

    if run(&systemctl("cat"))?.code != Some(0) {
        return Err(format!(
            "the service is not installed; run {LINUX_INSTALLER}"
        ));
    }

    expect_ok(run(&systemctl(verb))?, &format!("systemctl {verb}"))?;
    done(text)
}
