use std::path::{Path, PathBuf};

use clap::Args;

use crate::maintenance::doctor_check::CodedOutcome;
use crate::maintenance::service::expect_ok;
use crate::maintenance::service_plan::{
    Manager, bootout_cmd, daemon_reload_cmd, disable_now_cmd, plist_path, print_cmd, unit_path,
};
use crate::maintenance::service_run::Runner;

#[derive(Debug, Args)]
pub struct ServiceUninstallArgs {
    #[arg(long, help = "Confirm; your chats and settings are kept")]
    pub yes: bool,
}

pub fn uninstall(
    manager: &Manager,
    home: &Path,
    args: &ServiceUninstallArgs,
    run: Runner,
) -> Result<CodedOutcome, String> {
    if !args.yes {
        return Err("this removes the background service; pass --yes to confirm".to_owned());
    }

    match manager {
        Manager::Launchd { uid, home } => {
            if run(&print_cmd(*uid))?.code == Some(0) {
                expect_ok(run(&bootout_cmd(*uid))?, "launchctl bootout")?;
            }

            remove_file(&plist_path(home))?;
        }
        Manager::Systemd => {
            expect_ok(run(&disable_now_cmd())?, "systemctl disable")?;
            remove_file(&unit_path(home))?;
            expect_ok(run(&daemon_reload_cmd())?, "systemctl daemon-reload")?;
        }
    }

    Ok(CodedOutcome {
        text: "the service is removed; your chats and settings are kept".to_owned(),
        code: 0,
    })
}

fn remove_file(path: &PathBuf) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}
