/* ported from T3 Code (MIT): packages/provider-acp-registry/src/server/auth.ts */
use std::path::{Path, PathBuf};

use crate::acp_init::AuthMethod;
use crate::acp_sign_in::{Session, handshake};
use crate::acp_spec::{AcpAgentSpec, BASE_ENV};
use crate::acp_timeouts::Timeouts;

/* what the agent asked to be run in a terminal */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalLogin {
    pub method_id: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/* a named method must be a terminal one; else the first */
pub fn pick_login(methods: &[AuthMethod], wanted: Option<&str>) -> Result<TerminalLogin, String> {
    let mut terminal = methods
        .iter()
        .filter(|method| method.terminal_args.is_some());
    let method = match wanted {
        Some(id) => terminal.find(|method| method.id == id),
        None => terminal.next(),
    }
    .ok_or_else(|| "the agent offers no terminal sign-in".to_owned())?;
    let env = method.terminal_env.clone()?;

    Ok(TerminalLogin {
        method_id: method.id.clone(),
        args: method.terminal_args.clone().unwrap_or_default(),
        env,
    })
}

/* spec args first, then the method's; never the whole environment */
pub fn terminal_command(
    spec: &AcpAgentSpec,
    login: &TerminalLogin,
    lookup: impl Fn(&str) -> Option<String>,
) -> TerminalCommand {
    let named = BASE_ENV
        .iter()
        .copied()
        .chain(spec.env_allow.iter().map(String::as_str));
    let mut env: Vec<(String, String)> = named
        .filter_map(|name| lookup(name).map(|value| (name.to_owned(), value)))
        .collect();

    for (name, value) in &login.env {
        env.retain(|(known, _)| known != name);
        env.push((name.clone(), value.clone()));
    }

    TerminalCommand {
        program: spec.command.clone(),
        args: spec.args.iter().chain(&login.args).cloned().collect(),
        env,
    }
}

/* only reads sign-in methods; never signs in */
pub async fn terminal_login(
    spec: &AcpAgentSpec,
    cwd: &Path,
    timeouts: Timeouts,
    wanted: Option<&str>,
) -> Result<TerminalLogin, String> {
    let mut session = Session::open(spec, cwd, None, |_| {})?;
    let caps = handshake(&mut session.conn, timeouts).await;

    session.close(timeouts.kill_grace).await;

    let caps =
        caps?.ok_or_else(|| "the agent asked to sign in before it would say how".to_owned())?;

    pick_login(&caps.auth_methods, wanted)
}

#[cfg(test)]
#[path = "acp-terminal-login-tests.rs"]
mod tests;
