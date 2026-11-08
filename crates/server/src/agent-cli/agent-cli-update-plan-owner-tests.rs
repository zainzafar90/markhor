/* cases from T3 Code (MIT): maintenanceResolver.test.ts */
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use markhor_contract::harness::Harness;

use super::{UpdatePlan, plan_update};
use crate::agent_cli::spec::spec_of;

fn codex(resolved: &str, real: &str) -> UpdatePlan {
    let spec = spec_of(Harness::Codex).unwrap();

    plan_update(spec, Path::new(resolved), Path::new(real))
}

fn words<const N: usize>(args: [&str; N]) -> Vec<String> {
    args.map(str::to_owned).to_vec()
}

fn keg(kind: &str, name: &str) -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let prefix = std::fs::canonicalize(dir.path()).unwrap();
    let real = prefix.join(kind).join(name).join("0.5.0/bin/codex");

    std::fs::create_dir_all(prefix.join("bin")).unwrap();

    (dir, real.to_string_lossy().into_owned())
}

fn with_brew(dir: &tempfile::TempDir) -> PathBuf {
    let brew = std::fs::canonicalize(dir.path()).unwrap().join("bin/brew");

    std::fs::write(&brew, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&brew, std::fs::Permissions::from_mode(0o755)).unwrap();

    brew
}

#[test]
fn a_pnpm_global_install_gets_pnpm_with_the_build_approval() {
    let real = "/home/u/.local/share/pnpm/global/5/node_modules/@openai/codex/bin/codex.js";

    assert_eq!(
        codex("/home/u/.local/share/pnpm/codex", real),
        UpdatePlan::Package {
            program: "pnpm",
            args: words([
                "add",
                "-g",
                "--allow-build=@openai/codex",
                "@openai/codex@latest"
            ]),
        }
    );
}

#[test]
fn a_homebrew_formula_or_cask_is_upgraded_by_the_brew_of_its_own_prefix() {
    let (formula_dir, formula) = keg("Cellar", "codex");
    let (cask_dir, cask) = keg("Caskroom", "codex");
    let formula_brew = with_brew(&formula_dir);
    let cask_brew = with_brew(&cask_dir);

    assert_eq!(
        codex("/opt/homebrew/bin/codex", &formula),
        UpdatePlan::Brew {
            brew: formula_brew,
            args: words(["upgrade", "codex"])
        }
    );
    assert_eq!(
        codex("/opt/homebrew/bin/codex", &cask),
        UpdatePlan::Brew {
            brew: cask_brew,
            args: words(["upgrade", "--cask", "codex"])
        }
    );
}

#[test]
fn a_keg_with_no_brew_beside_it_or_owned_by_mise_is_left_to_the_user() {
    let (_alone, no_brew) = keg("Cellar", "codex");
    let (mise_dir, mise) = keg("Cellar", "mise");

    with_brew(&mise_dir);

    assert_eq!(
        codex("/opt/homebrew/bin/codex", &no_brew),
        UpdatePlan::Manual
    );
    assert_eq!(codex("/opt/homebrew/bin/codex", &mise), UpdatePlan::Manual);
}

#[test]
fn a_volta_install_is_updated_by_volta() {
    let plan = codex(
        "/home/u/.volta/bin/codex",
        "/home/u/.volta/tools/image/packages/@openai/codex/lib/node_modules/@openai/codex/bin/codex.js",
    );

    assert_eq!(
        plan,
        UpdatePlan::Package {
            program: "volta",
            args: words(["install", "@openai/codex@latest"]),
        }
    );
}

#[test]
fn a_mise_shim_or_npm_install_is_updated_by_mise() {
    let shim = codex("/home/u/.local/share/mise/shims/codex", "/usr/bin/mise");
    let npm = codex(
        "/home/u/.local/share/mise/installs/npm-openai-codex/0.5.0/bin/codex",
        "/home/u/.local/share/mise/installs/npm-openai-codex/0.5.0/lib/node_modules/@openai/codex/bin/codex.js",
    );
    let want = UpdatePlan::Package {
        program: "mise",
        args: words(["use", "-g", "npm:@openai/codex@latest"]),
    };

    assert_eq!(shim, want);
    assert_eq!(npm, want);
}
