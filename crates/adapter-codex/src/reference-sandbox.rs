use std::path::{Path, PathBuf};

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_controls::{PermissionMode, TurnControls};

const FULL_ACCESS: &str = "Codex cannot keep reference folders read-only in Full access, so this chat did not run. Use Ask or Auto-accept edits, or remove the project's reference folders.";
const WRITABLE: &str = "Codex's sandbox can write to a reference folder inside the project or a temp folder, so this chat did not run. Move the reference folder elsewhere or remove it.";

/* roots are canonical; Ask runs a read-only sandbox */
pub fn refuse_unprotected(
    controls: &TurnControls,
    cwd: &str,
    roots: &[PathBuf],
) -> Result<(), AdapterError> {
    refuse_with(controls, &sandbox_writable(cwd), roots)
}

/* the workspace-write sandbox's default writable roots */
fn sandbox_writable(cwd: &str) -> Vec<PathBuf> {
    [Path::new(cwd), Path::new("/tmp"), &std::env::temp_dir()]
        .map(|root| root.canonicalize().unwrap_or_else(|_| root.to_path_buf()))
        .to_vec()
}

fn refuse_with(
    controls: &TurnControls,
    writable: &[PathBuf],
    roots: &[PathBuf],
) -> Result<(), AdapterError> {
    let exposed = |root: &PathBuf| {
        writable
            .iter()
            .any(|open| root.starts_with(open) || open.starts_with(root))
    };

    if roots.is_empty() {
        return Ok(());
    }

    match controls.permission_mode {
        PermissionMode::Ask => Ok(()),
        PermissionMode::FullAccess => Err(AdapterError::InvalidRequest(FULL_ACCESS.to_owned())),
        PermissionMode::AutoAcceptEdits | PermissionMode::Auto => match roots.iter().any(exposed) {
            true => Err(AdapterError::InvalidRequest(WRITABLE.to_owned())),
            false => Ok(()),
        },
    }
}

#[cfg(test)]
mod tests {
    use markhor_contract::agent_controls::PlanMode;

    use super::*;

    fn controls(mode: PermissionMode) -> TurnControls {
        TurnControls {
            permission_mode: mode,
            plan: PlanMode::Off,
            effort: None,
        }
    }

    fn paths(list: &[&str]) -> Vec<PathBuf> {
        list.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn full_access_has_no_sandbox_to_protect_a_reference() {
        let full = controls(PermissionMode::FullAccess);

        assert!(refuse_with(&full, &[], &paths(&["/refs"])).is_err());
        assert!(refuse_with(&full, &[], &[]).is_ok());
    }

    #[test]
    fn a_workspace_write_sandbox_cannot_protect_a_reference_it_can_write() {
        let writable = paths(&["/work", "/tmp"]);

        for mode in [PermissionMode::AutoAcceptEdits, PermissionMode::Auto] {
            let edits = controls(mode);

            for exposed in ["/work/refs", "/tmp/refs", "/work", "/"] {
                let refused = refuse_with(&edits, &writable, &paths(&[exposed]));

                assert!(refused.is_err(), "{mode:?} {exposed}");
            }

            assert!(refuse_with(&edits, &writable, &paths(&["/elsewhere/refs"])).is_ok());
        }
    }

    #[test]
    fn a_read_only_sandbox_protects_any_reference() {
        let ask = controls(PermissionMode::Ask);

        assert!(refuse_with(&ask, &paths(&["/work"]), &paths(&["/work/refs"])).is_ok());
    }
}
