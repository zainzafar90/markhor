/* cases from T3 Code (MIT): CodexDriver.test.ts and providerMaintenanceRunner.test.ts */
use std::path::{Path, PathBuf};

use markhor_contract::harness::Harness;

use super::{UpdatePlan, plan_update};
use crate::agent_cli::spec::spec_of;

fn codex(resolved: &str, real: &str) -> UpdatePlan {
    let spec = spec_of(Harness::Codex).unwrap();

    plan_update(spec, Path::new(resolved), Path::new(real))
}

fn standalone(home: &str) -> UpdatePlan {
    UpdatePlan::Native {
        env: vec![("CODEX_HOME", PathBuf::from(home))],
    }
}

fn npm_in(prefix: &str) -> UpdatePlan {
    UpdatePlan::Package {
        program: "npm",
        args: [
            "install",
            "-g",
            "--prefix",
            prefix,
            "--allow-scripts=@openai/codex",
            "@openai/codex@latest",
        ]
        .map(str::to_owned)
        .to_vec(),
    }
}

#[test]
fn a_standalone_install_runs_its_own_updater_in_its_own_home() {
    assert_eq!(
        codex(
            "/work/codex-home/packages/standalone/bin/codex",
            "/work/codex-home/packages/standalone/bin/codex"
        ),
        standalone("/work/codex-home")
    );
    assert_eq!(
        codex(
            "/packages/standalone/bin/codex",
            "/packages/standalone/bin/codex"
        ),
        standalone("/")
    );
}

#[test]
fn the_home_keeps_its_letter_case() {
    assert_eq!(
        codex(
            "/Users/Zain/.codex/Packages/Standalone/bin/codex",
            "/Users/Zain/.codex/Packages/Standalone/bin/codex"
        ),
        standalone("/Users/Zain/.codex")
    );
}

#[test]
fn an_npm_install_gets_the_npm_command_for_its_prefix() {
    let real = "/usr/local/lib/node_modules/@openai/codex/bin/codex.js";

    assert_eq!(codex("/usr/local/bin/codex", real), npm_in("/usr/local"));
}

#[test]
fn a_standalone_looking_launcher_over_an_npm_install_is_still_npm() {
    let real = "/opt/node/lib/node_modules/@openai/codex/bin/codex.js";

    assert_eq!(
        codex("/work/packages/standalone/bin/codex", real),
        npm_in("/opt/node")
    );
}

#[test]
fn bun_and_yarn_installs_get_their_own_commands() {
    let bun = codex("/home/u/.bun/bin/codex", "/home/u/.bun/bin/codex");
    let yarn = codex(
        "/home/u/.config/yarn/global/node_modules/.bin/codex",
        "/home/u/.config/yarn/global/node_modules/@openai/codex/bin/codex.js",
    );

    assert!(matches!(bun, UpdatePlan::Package { program: "bun", .. }));
    assert!(matches!(
        yarn,
        UpdatePlan::Package {
            program: "yarn",
            ..
        }
    ));
}

#[test]
fn an_install_nobody_can_prove_is_left_to_the_user() {
    assert_eq!(
        codex("/opt/codex/bin/codex", "/opt/codex/bin/codex"),
        UpdatePlan::Manual
    );
    assert_eq!(
        codex(
            "/proj/node_modules/.bin/codex",
            "/proj/node_modules/@openai/codex/bin/codex.js"
        ),
        UpdatePlan::Manual
    );
    assert_eq!(
        codex(
            "/a",
            "/a/node_modules/x/lib/node_modules/@openai/codex/bin/codex.js"
        ),
        UpdatePlan::Manual
    );
}

#[test]
fn other_agents_keep_their_own_updater() {
    let spec = spec_of(Harness::Claude).unwrap();
    let plan = plan_update(
        spec,
        Path::new("/usr/bin/claude"),
        Path::new("/usr/bin/claude"),
    );

    assert_eq!(plan, UpdatePlan::Native { env: Vec::new() });
}
