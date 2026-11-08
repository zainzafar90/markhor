/* ported from T3 Code (MIT): apps/server/src/provider/Drivers/CodexDriver.ts */
use std::path::{Path, PathBuf};

use markhor_contract::harness::Harness;

use crate::agent_cli::spec::CliSpec;
use crate::agent_cli::update_brew::{homebrew_keg, homebrew_plan};

const CODEX_PACKAGE: &str = "@openai/codex";
const STANDALONE: &str = "/packages/standalone/";
const NPM_PACKAGE_DIR: &str = "/lib/node_modules/@openai/codex/";

/* how one install gets updated */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdatePlan {
    /* the agent's own updater, with these folder variables */
    Native {
        env: Vec<(&'static str, PathBuf)>,
    },
    /* the package manager that owns the install */
    Package {
        program: &'static str,
        args: Vec<String>,
    },
    /* the brew of the keg's own prefix */
    Brew {
        brew: PathBuf,
        args: Vec<String>,
    },
    /* nothing safe to run */
    Manual,
}

pub fn plan_update(spec: &CliSpec, resolved: &Path, real: &Path) -> UpdatePlan {
    if spec.harness != Harness::Codex {
        return UpdatePlan::Native { env: Vec::new() };
    }

    let paths = [resolved, real].map(slashed);
    let npm = npm_prefix(&real.to_string_lossy());

    /* codex update hits the wrong install under npm */
    if npm.is_none()
        && let Some(home) = [real, resolved].into_iter().find_map(standalone_home)
    {
        return UpdatePlan::Native {
            env: vec![("CODEX_HOME", home)],
        };
    }

    if paths.iter().any(|path| path.contains("/.bun/bin/")) {
        return package("bun", ["i", "-g", "@openai/codex@latest"]);
    }

    if paths.iter().any(|path| is_pnpm_global(path)) {
        return package(
            "pnpm",
            [
                "add",
                "-g",
                &format!("--allow-build={CODEX_PACKAGE}"),
                &format!("{CODEX_PACKAGE}@latest"),
            ],
        );
    }

    if paths.iter().any(|path| is_yarn_global(path)) {
        return package("yarn", ["global", "add", "@openai/codex@latest"]);
    }

    if paths.iter().any(|path| path.contains("/.volta/")) {
        return package("volta", ["install", "@openai/codex@latest"]);
    }

    if paths.iter().any(|path| is_mise_owned(path)) {
        return package("mise", ["use", "-g", "npm:@openai/codex@latest"]);
    }

    match npm {
        Some(prefix) => package(
            "npm",
            [
                "install",
                "-g",
                "--prefix",
                &prefix,
                &format!("--allow-scripts={CODEX_PACKAGE}"),
                &format!("{CODEX_PACKAGE}@latest"),
            ],
        ),
        None => homebrew_keg(&real.to_string_lossy()).map_or(UpdatePlan::Manual, homebrew_plan),
    }
}

/* the real path decides who owns the install */
pub async fn plan_installed(spec: &CliSpec, binary: &Path) -> UpdatePlan {
    let real = match tokio::fs::canonicalize(binary).await {
        Ok(real) => real,
        Err(error) => {
            tracing::warn!(%error, harness = spec.binary, "install path not resolved");

            binary.to_path_buf()
        }
    };

    plan_update(spec, binary, &real)
}

/* the line shown beside the update button */
pub fn shown_command(spec: &CliSpec, plan: &UpdatePlan) -> String {
    match plan {
        UpdatePlan::Native { .. } => spec.update_command(),
        UpdatePlan::Package { program, args } => std::iter::once(*program)
            .chain(args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" "),
        UpdatePlan::Brew { args, .. } => format!("brew {}", args.join(" ")),
        UpdatePlan::Manual => spec.install_command.to_owned(),
    }
}

fn package<const N: usize>(program: &'static str, args: [&str; N]) -> UpdatePlan {
    UpdatePlan::Package {
        program,
        args: args.map(str::to_owned).to_vec(),
    }
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase()
}

/* the folder holding packages/standalone; ASCII lowercase keeps offsets */
fn standalone_home(path: &Path) -> Option<PathBuf> {
    let text = path.to_string_lossy().replace('\\', "/");
    let at = text.to_ascii_lowercase().find(STANDALONE)?;

    Some(PathBuf::from(match at {
        0 => "/",
        _ => &text[..at],
    }))
}

fn is_pnpm_global(path: &str) -> bool {
    [
        "/.local/share/pnpm/",
        "/library/pnpm/",
        "/local/share/pnpm/",
        "/appdata/local/pnpm/",
        "/pnpm/global/",
    ]
    .iter()
    .any(|marker| path.contains(marker))
}

fn is_mise_owned(path: &str) -> bool {
    path.contains("/mise/shims/") || path.contains("/mise/installs/npm-")
}

fn is_yarn_global(path: &str) -> bool {
    path.contains("/yarn/global/node_modules/") || path.contains("/yarn/data/global/node_modules/")
}

/* nested node_modules means a project install */
fn npm_prefix(real: &str) -> Option<String> {
    let slashed = real.replace('\\', "/");
    let at = slashed.to_ascii_lowercase().rfind(NPM_PACKAGE_DIR)?;
    let before = &slashed[..at];

    if before.to_ascii_lowercase().contains("/node_modules/") {
        return None;
    }

    Some(if at == 0 {
        "/".to_owned()
    } else {
        before.to_owned()
    })
}

#[cfg(test)]
#[path = "agent-cli-update-plan-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "agent-cli-update-plan-owner-tests.rs"]
mod owner_tests;
