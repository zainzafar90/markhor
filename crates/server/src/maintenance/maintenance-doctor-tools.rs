use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use markhor_contract::agent_version::{AgentVersion, binary_version, upgrade_message};

use crate::agent_cli::find::on_path;
use crate::agent_cli::spec::MANAGED;
use crate::maintenance::doctor_check::{Check, Level};

pub const VERSION_DEADLINE: Duration = Duration::from_secs(5);
const TAILSCALE_APP: &str = "/Applications/Tailscale.app/Contents/MacOS/Tailscale";

pub struct Probe {
    pub path: Option<OsString>,
    pub deadline: Duration,
}

struct Tool<'a> {
    name: &'a str,
    binaries: &'a [&'a str],
    missing: Level,
    fix: &'a str,
    minimum: Option<(AgentVersion, &'a str)>,
}

pub fn tool_checks(probe: &Probe) -> Vec<Check> {
    let mut checks: Vec<Check> = MANAGED
        .iter()
        .map(|spec| {
            let binaries: Vec<&str> = std::iter::once(spec.binary)
                .chain(spec.alt_binary)
                .collect();
            let minimum = Some((spec.minimum, spec.install_command));

            check_tool(
                probe,
                &Tool {
                    name: spec.name,
                    binaries: &binaries,
                    missing: Level::Warn,
                    fix: spec.install_command,
                    minimum,
                },
            )
        })
        .collect();

    if !checks.iter().any(|check| check.level == Level::Pass) {
        checks.push(Check::fail(
            "agents",
            "no agent CLI is usable",
            "install one of the agents above",
        ));
    }

    let others = [
        ("git", vec!["git"], Level::Fail, "install git"),
        (
            "gh",
            vec!["gh"],
            Level::Warn,
            "install the GitHub CLI: brew install gh",
        ),
        (
            "Tailscale",
            vec!["tailscale", TAILSCALE_APP],
            Level::Warn,
            "install Tailscale to reach Markhor from your phone",
        ),
    ];

    for (name, binaries, missing, fix) in &others {
        let tool = Tool {
            name,
            binaries,
            missing: *missing,
            fix,
            minimum: None,
        };

        checks.push(check_tool(probe, &tool));
    }

    checks
}

fn check_tool(probe: &Probe, tool: &Tool) -> Check {
    let found = tool
        .binaries
        .iter()
        .find_map(|name| on_path(Path::new(name), probe.path.as_deref()));
    let Some(binary) = found else {
        return Check::at(tool.missing, tool.name, "not found on PATH", tool.fix);
    };

    match binary_version(&binary, probe.deadline) {
        Err(error) if error.contains("timed out") => Check::at(
            tool.missing.max(Level::Warn),
            tool.name,
            format!(
                "did not answer --version within {}s",
                probe.deadline.as_secs()
            ),
            "run it once by hand to see what it is waiting for",
        ),
        Err(error) => Check::at(
            tool.missing.max(Level::Warn),
            tool.name,
            error,
            "reinstall it",
        ),
        Ok(reported) => version_check(tool, &binary, &reported),
    }
}

fn version_check(tool: &Tool, binary: &Path, reported: &str) -> Check {
    let Some(version) = AgentVersion::find(reported) else {
        return Check::pass(tool.name, format!("found at {}", binary.display()));
    };
    let old = tool
        .minimum
        .and_then(|(minimum, how)| upgrade_message(tool.name, reported, minimum, how));

    match old {
        Some(message) => Check::warn(tool.name, message, "update it"),
        None => Check::pass(tool.name, format!("{version} at {}", binary.display())),
    }
}
