use std::ffi::OsString;
use std::path::Path;

use markhor_adapter_acp::AcpAgentSpec;
use markhor_contract::antigravity::ANTIGRAVITY_ID;

use crate::antigravity::layout::{agent_root, installed_entry};
use crate::antigravity::pin::{current_pin, launch_args};
use crate::antigravity::spec::{HOME_VAR, check_home, managed_spec};

/* `None` when the id has no managed install and --command rules */
pub fn plan_managed(
    pick: Pick<'_>,
    data_dir: &Path,
    home: Option<OsString>,
) -> Option<Result<AcpAgentSpec, String>> {
    let managed = pick.id == ANTIGRAVITY_ID && pick.command.is_none();

    managed.then(|| managed_antigravity(pick.label, data_dir, home))
}

/* what the person typed to `acp add` */
#[derive(Clone, Copy)]
pub struct Pick<'a> {
    pub id: &'a str,
    pub command: Option<&'a str>,
    pub label: Option<&'a str>,
}

fn managed_antigravity(
    label: Option<&str>,
    data_dir: &Path,
    home: Option<OsString>,
) -> Result<AcpAgentSpec, String> {
    check_home(home)?;

    let pin = current_pin().map_err(|error| error.to_string())?;
    let entry = installed_entry(&agent_root(data_dir), &pin.entry).ok_or_else(|| {
        "Antigravity is not installed; use Install Antigravity in the app's Agents settings"
            .to_owned()
    })?;
    let spec = managed_spec(entry, launch_args(std::env::consts::OS))?;

    Ok(AcpAgentSpec {
        label: label.map_or(spec.label, str::to_owned),
        ..spec
    })
}

pub fn home_from_env() -> Option<OsString> {
    std::env::var_os(HOME_VAR)
}

#[cfg(test)]
#[path = "acp-managed-tests.rs"]
mod tests;
