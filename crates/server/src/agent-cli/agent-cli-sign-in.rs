use std::path::Path;

use futures::future::join_all;
use zenro_contract::agent_cli::{ProviderSignIn, SignInState};

use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::parse::{
    SignIn, merge_pi, parse_claude, parse_codex, parse_opencode, parse_pi_provider,
};
use crate::agent_cli::run::{Ended, run_capped_with};
use crate::agent_cli::spec::{CliSpec, PI_PROVIDERS, StatusReader};

const STATUS_CAP: usize = 16 * 1024;

pub async fn check_sign_in(spec: &CliSpec, config: &AgentCliConfig, binary: &Path) -> SignIn {
    check_sign_in_with(spec, config, binary, &[]).await
}

/* env: one account's folder variable; the Default account has none */
pub async fn check_sign_in_with(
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

    let checks = PI_PROVIDERS.map(|provider| async move {
        match status_text(spec, config, binary, &[provider], env).await {
            Some(text) => parse_pi_provider(provider, &text),
            None => ProviderSignIn {
                provider: provider.to_owned(),
                state: SignInState::Unknown,
            },
        }
    });

    merge_pi(join_all(checks).await)
}

fn read_text(reader: StatusReader, text: &str) -> SignIn {
    match reader {
        StatusReader::ClaudeJson => parse_claude(text),
        StatusReader::CodexText => parse_codex(text),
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

    match run_capped_with(binary, &args, env, config.probe_limit, STATUS_CAP).await {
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
