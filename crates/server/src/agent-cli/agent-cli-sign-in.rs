use std::path::Path;

use futures::future::join_all;
use markhor_contract::agent_cli::{ProviderSignIn, SignInState};

use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::parse::{
    SignIn, merge_pi, parse_claude, parse_codex, parse_cursor, parse_opencode, parse_pi_provider,
};
use crate::agent_cli::pi_providers::{LIST_MODELS_ARGS, providers_to_check};
use crate::agent_cli::run::{Ended, run_capped};
use crate::agent_cli::spec::{CliSpec, StatusReader};

const STATUS_CAP: usize = 16 * 1024;

/* env: one account's folder variable; the Default account has none */
pub async fn check_sign_in(
    spec: &CliSpec,
    config: &AgentCliConfig,
    binary: &Path,
    env: &[(&str, &Path)],
) -> SignIn {
    if spec.status_reader != StatusReader::PiProvider {
        return match status_text(spec, config, binary, &[], env).await {
            Some(text) => read_text(spec.status_reader, &text),
            None => SignIn::unknown(),
        };
    }

    let listing = listed_models(config, binary, env).await;
    let names = providers_to_check(listing.as_deref());
    let checks = names.iter().map(|provider| async move {
        match status_text(spec, config, binary, &[provider.as_str()], env).await {
            Some(text) => parse_pi_provider(provider, &text),
            None => ProviderSignIn {
                provider: provider.clone(),
                state: SignInState::Unknown,
            },
        }
    });

    merge_pi(join_all(checks).await)
}

/* pi lists only providers it can use */
async fn listed_models(
    config: &AgentCliConfig,
    binary: &Path,
    env: &[(&str, &Path)],
) -> Option<String> {
    let done = run_capped(
        binary,
        &LIST_MODELS_ARGS,
        env,
        config.probe_limit,
        STATUS_CAP,
    )
    .await
    .ok()?;

    (done.ended != Ended::TimedOut).then_some(done.text)
}

fn read_text(reader: StatusReader, text: &str) -> SignIn {
    match reader {
        StatusReader::ClaudeJson => parse_claude(text),
        StatusReader::CodexText => parse_codex(text),
        StatusReader::CursorText => parse_cursor(text),
        StatusReader::OpenCodeList => parse_opencode(text),
        StatusReader::PiProvider => SignIn::unknown(),
    }
}

async fn status_text(
    spec: &CliSpec,
    config: &AgentCliConfig,
    binary: &Path,
    extra: &[&str],
    env: &[(&str, &Path)],
) -> Option<String> {
    let args: Vec<&str> = spec.status_args.iter().chain(extra).copied().collect();

    match run_capped(binary, &args, env, config.probe_limit, STATUS_CAP).await {
        Ok(done) if done.ended == Ended::TimedOut => {
            tracing::warn!(harness = spec.binary, "sign-in check timed out");

            None
        }
        Ok(done) => Some(done.text),
        Err(error) => {
            tracing::warn!(harness = spec.binary, %error, "sign-in check could not run");

            None
        }
    }
}

#[cfg(test)]
#[path = "agent-cli-sign-in-tests.rs"]
mod tests;
