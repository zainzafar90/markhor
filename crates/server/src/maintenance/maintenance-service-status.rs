use serde::Serialize;

use crate::maintenance::doctor_check::CodedOutcome;
use crate::maintenance::service_plan::{Manager, launchd_state, plist_path, print_cmd, systemctl};
use crate::maintenance::service_run::Runner;

#[derive(Serialize)]
struct ServiceState {
    manager: &'static str,
    installed: bool,
    running: bool,
    state: String,
}

fn read_state(manager: &Manager, run: Runner) -> Result<ServiceState, String> {
    match manager {
        Manager::Launchd { uid, home } => {
            let out = run(&print_cmd(*uid))?;
            let loaded = out.code == Some(0);
            let state = match loaded {
                true => launchd_state(&out.stdout),
                false => "not loaded".to_owned(),
            };

            Ok(ServiceState {
                manager: "launchd",
                installed: loaded || plist_path(home).is_file(),
                running: loaded && state == "running",
                state,
            })
        }
        Manager::Systemd => {
            let installed = run(&systemctl("cat"))?.code == Some(0);
            let state = run(&systemctl("is-active"))?.stdout.trim().to_owned();

            Ok(ServiceState {
                manager: "systemd",
                installed,
                running: state == "active",
                state,
            })
        }
    }
}

pub fn status(manager: &Manager, json: bool, run: Runner) -> Result<CodedOutcome, String> {
    let state = read_state(manager, run)?;
    let text = match json {
        true => serde_json::to_string_pretty(&state)
            .map_err(|error| format!("cannot encode status: {error}"))?,
        false => format!(
            "markhor service is {}\nmanager     {}\ninstalled   {}\nstate       {}",
            if state.running {
                "running"
            } else {
                "not running"
            },
            state.manager,
            if state.installed { "yes" } else { "no" },
            state.state
        ),
    };

    /* exit 3 matches markhor status */
    Ok(CodedOutcome {
        text,
        code: if state.running { 0 } else { 3 },
    })
}
