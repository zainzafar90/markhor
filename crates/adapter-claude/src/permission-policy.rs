use std::ffi::{OsStr, OsString};
use std::path::Path;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use serde::Deserialize;

use crate::configured_model::native_settings_files;

const SANDBOX_ENV: &str = "IS_SANDBOX";
const ROOT_REFUSAL: &str = "Full access isn't available: Claude Code refuses to skip permission prompts when it runs as root. Choose Auto or Ask, or run Markhor as a non-root user.";

/* modes the CLI may refuse to launch */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gated {
    Bypass,
    Auto,
}

/* settings can hold secrets: read switches only */
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Switches {
    disable_auto_mode: Option<String>,
    permissions: Option<PermissionSwitches>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PermissionSwitches {
    disable_bypass_permissions_mode: Option<String>,
    disable_auto_mode: Option<String>,
}

impl Switches {
    fn turns_off(&self, gated: Gated) -> bool {
        let off = |value: Option<&String>| value.is_some_and(|value| value == "disable");
        let permissions = self.permissions.as_ref();

        match gated {
            Gated::Bypass => {
                off(permissions.and_then(|p| p.disable_bypass_permissions_mode.as_ref()))
            }
            Gated::Auto => {
                off(self.disable_auto_mode.as_ref())
                    || off(permissions.and_then(|p| p.disable_auto_mode.as_ref()))
            }
        }
    }
}

fn gated(controls: &TurnControls) -> Option<Gated> {
    match (controls.plan, controls.permission_mode) {
        (PlanMode::Off, PermissionMode::FullAccess) => Some(Gated::Bypass),
        (PlanMode::Off, PermissionMode::Auto) => Some(Gated::Auto),
        _ => None,
    }
}

/* the CLI exits at start on these */
pub fn refuse_gated_mode(
    controls: &TurnControls,
    cwd: &Path,
    config_root: Option<&Path>,
) -> Result<(), AdapterError> {
    let Some(gated) = gated(controls) else {
        return Ok(());
    };

    if gated == Gated::Bypass
        && root_refuses_bypass(running_as_root(), std::env::var_os(SANDBOX_ENV))
    {
        return Err(AdapterError::InvalidRequest(ROOT_REFUSAL.to_owned()));
    }

    let mut files = native_settings_files(cwd, config_root);

    if let Some(root) = config_root {
        files.push(root.join("remote-settings.json"));
    }

    let blocking = files
        .iter()
        .find(|path| read_switches(path).is_some_and(|switches| switches.turns_off(gated)));

    match blocking {
        Some(path) => Err(AdapterError::InvalidRequest(turned_off(gated, path))),
        None => Ok(()),
    }
}

fn turned_off(gated: Gated, path: &Path) -> String {
    let path = path.display();

    match gated {
        Gated::Bypass => format!(
            "Full access is turned off by Claude Code's disableBypassPermissionsMode setting in {path}. Choose Auto or Ask."
        ),
        Gated::Auto => format!(
            "Auto is turned off by Claude Code's disableAutoMode setting in {path}. Choose Auto-accept edits or Ask."
        ),
    }
}

fn running_as_root() -> bool {
    /* SAFETY: geteuid has no preconditions */
    unsafe { libc::geteuid() == 0 }
}

/* IS_SANDBOX=1 lets the CLI bypass as root */
fn root_refuses_bypass(root: bool, sandbox: Option<OsString>) -> bool {
    root && sandbox.as_deref() != Some(OsStr::new("1"))
}

fn read_switches(path: &Path) -> Option<Switches> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(path = %path.display(), kind = ?error.kind(), "claude settings unreadable");

            return None;
        }
    };

    match serde_json::from_str(&text) {
        Ok(switches) => Some(switches),
        Err(_) => {
            tracing::warn!(path = %path.display(), "claude settings unparseable, mode switches skipped");

            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn switches(json: &str) -> Switches {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn only_root_without_the_cli_sandbox_flag_loses_full_access() {
        assert!(root_refuses_bypass(true, None));
        assert!(root_refuses_bypass(true, Some("0".into())));
        assert!(!root_refuses_bypass(true, Some("1".into())));
        assert!(!root_refuses_bypass(false, None));
    }

    #[test]
    fn a_mode_is_off_only_when_its_own_switch_says_disable() {
        let bypass = switches(r#"{"permissions":{"disableBypassPermissionsMode":"disable"}}"#);
        let auto = switches(r#"{"permissions":{"disableAutoMode":"disable"}}"#);
        let empty = switches(r#"{"permissions":null,"disableAutoMode":"enable"}"#);

        assert!(bypass.turns_off(Gated::Bypass));
        assert!(!bypass.turns_off(Gated::Auto));
        assert!(auto.turns_off(Gated::Auto));
        assert!(!auto.turns_off(Gated::Bypass));
        assert!(!empty.turns_off(Gated::Auto));
    }

    #[test]
    fn plan_mode_launches_as_plan_so_nothing_is_gated() {
        let controls = TurnControls {
            permission_mode: PermissionMode::FullAccess,
            plan: PlanMode::On,
            effort: None,
        };

        assert_eq!(gated(&controls), None);
    }
}
