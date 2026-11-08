use std::path::Path;

use markhor_contract::agent_cli::{AgentCliStatus, AgentCliView, SignInState};
use markhor_contract::agent_version::{AgentVersion, upgrade_message};

use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::find::{Located, locate_blocking};
use crate::agent_cli::parse::SignIn;
use crate::agent_cli::run::{Ended, run_capped};
use crate::agent_cli::sign_in::check_sign_in;
use crate::agent_cli::spec::CliSpec;
use crate::agent_cli::update_plan::{plan_installed, shown_command};

const VERSION_CAP: usize = 4 * 1024;

struct Facts {
    status: AgentCliStatus,
    binary: Option<String>,
    off_path: Option<String>,
    version: Option<String>,
    sign_in: SignIn,
    fix: Option<String>,
}

impl Facts {
    fn new(status: AgentCliStatus, fix: Option<String>) -> Self {
        Self {
            status,
            binary: None,
            off_path: None,
            version: None,
            sign_in: SignIn::unknown(),
            fix,
        }
    }
}

pub async fn probe_agent(
    spec: &CliSpec,
    config: &AgentCliConfig,
    enabled: bool,
    checked_at: String,
) -> AgentCliView {
    let facts = gather(spec, config).await;
    let installable = facts.status == AgentCliStatus::NotInstalled;
    let update_command = shown_update_command(spec, facts.binary.as_deref()).await;

    AgentCliView {
        harness: spec.harness,
        status: facts.status,
        enabled,
        binary_path: facts.binary,
        off_path_at: facts.off_path,
        version: facts.version,
        minimum_version: spec.minimum.to_string(),
        sign_in: facts.sign_in.state,
        account: facts.sign_in.account,
        providers: facts.sign_in.providers,
        fix: facts.fix,
        update_command,
        login_command: spec.login_command.to_owned(),
        install_command: installable.then(|| spec.install_command.to_owned()),
        checked_at,
        update: None,
        latest_version: None,
        update_available: None,
    }
}

async fn shown_update_command(spec: &CliSpec, binary: Option<&str>) -> String {
    let Some(binary) = binary else {
        return spec.update_command();
    };

    shown_command(spec, &plan_installed(spec, Path::new(binary)).await)
}

async fn gather(spec: &CliSpec, config: &AgentCliConfig) -> Facts {
    let located = match locate_blocking(spec, config).await {
        Ok(located) => located,
        Err(error) => return Facts::new(AgentCliStatus::Unknown, Some(error)),
    };

    match located {
        Located::Missing => Facts::new(
            AgentCliStatus::NotInstalled,
            Some(missing_fix(spec, config)),
        ),
        Located::OffPath(found) => Facts {
            off_path: Some(found.display().to_string()),
            ..Facts::new(
                AgentCliStatus::NotInstalled,
                Some(off_path_fix(spec, &found)),
            )
        },
        Located::OnPath(binary) => installed(spec, config, &binary).await,
    }
}

fn missing_fix(spec: &CliSpec, config: &AgentCliConfig) -> String {
    match config.overrides.get(&spec.harness) {
        Some(set) => format!(
            "{} points at {}, which is not an executable file.",
            spec.bin_env,
            set.display()
        ),
        None => format!("{} is not installed on this machine.", spec.name),
    }
}

fn off_path_fix(spec: &CliSpec, found: &Path) -> String {
    format!(
        "Found at {}, but not on the server's PATH. Add its folder to PATH or set {}.",
        found.display(),
        spec.bin_env
    )
}

async fn installed(spec: &CliSpec, config: &AgentCliConfig, binary: &Path) -> Facts {
    let (version, sign_in) = tokio::join!(
        read_version(spec, config, binary),
        check_sign_in(spec, config, binary, &[])
    );
    let base = Facts {
        binary: Some(binary.display().to_string()),
        sign_in,
        ..Facts::new(AgentCliStatus::Unknown, None)
    };

    match version {
        Err(why) => Facts {
            fix: Some(why),
            ..base
        },
        Ok(found) => with_version(spec, found, base),
    }
}

fn with_version(spec: &CliSpec, found: AgentVersion, base: Facts) -> Facts {
    let version = Some(found.to_string());

    if let Some(message) = upgrade_message(
        spec.name,
        &found.to_string(),
        spec.minimum,
        spec.upgrade_hint,
    ) {
        return Facts {
            status: AgentCliStatus::TooOld,
            version,
            sign_in: SignIn::unknown(),
            fix: Some(message),
            ..base
        };
    }

    let (status, fix) = match base.sign_in.state {
        SignInState::SignedIn => (AgentCliStatus::Ready, None),
        SignInState::SignedOut => (
            AgentCliStatus::SignedOut,
            Some(spec.signed_out_fix.to_owned()),
        ),
        SignInState::Unknown => (
            AgentCliStatus::Unknown,
            Some("Could not read the sign-in state; press Check again.".to_owned()),
        ),
    };

    Facts {
        status,
        version,
        fix,
        ..base
    }
}

pub async fn read_version(
    spec: &CliSpec,
    config: &AgentCliConfig,
    binary: &Path,
) -> Result<AgentVersion, String> {
    let ran = run_capped(binary, &["--version"], &[], config.probe_limit, VERSION_CAP).await;
    let captured = ran.map_err(|error| {
        tracing::warn!(harness = spec.binary, %error, "version probe could not run");

        format!("{} --version could not run.", spec.binary)
    })?;

    match captured.ended {
        Ended::TimedOut => Err(format!("{} --version timed out.", spec.binary)),
        Ended::Exited(code) if code != Some(0) => Err(format!(
            "{} --version failed (exit {}).",
            spec.binary,
            code.map_or("signal".to_owned(), |c| c.to_string())
        )),
        Ended::Exited(_) => AgentVersion::find(&captured.text)
            .ok_or_else(|| format!("{} --version printed no version number.", spec.binary)),
    }
}

#[cfg(test)]
#[path = "agent-cli-probe-tests.rs"]
mod tests;
