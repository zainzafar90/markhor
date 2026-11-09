use std::ffi::OsString;
use std::path::Path;

use markhor_contract::ids::RunId;

use crate::scope_run::{BOUND, judged, run};

/* Linux only: a systemd scope holds every process of a run */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeManager {
    User,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    manager: ScopeManager,
    unit: String,
}

/* user manager for a user server, system for root */
pub fn pick_manager(root: bool, user_bus: bool, system_bus: bool) -> Option<ScopeManager> {
    match (root, user_bus, system_bus) {
        (true, _, true) => Some(ScopeManager::System),
        (false, true, _) => Some(ScopeManager::User),
        _ => None,
    }
}

/* one server's units; boot finds them by this prefix */
pub fn unit_prefix() -> String {
    format!("markhor-cursor-{}-", markhor_run_cgroup::namespace())
}

impl Scope {
    pub fn new(manager: ScopeManager, run_id: RunId) -> Self {
        Self::named(manager, format!("{}{run_id}", unit_prefix()))
    }

    pub fn named(manager: ScopeManager, unit: String) -> Self {
        Self { manager, unit }
    }

    /* none off Linux, without systemd-run, or without a manager */
    pub fn detect_manager() -> Option<ScopeManager> {
        if !cfg!(target_os = "linux") {
            return None;
        }

        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
        let user_bus = runtime.is_some_and(|dir| dir.join("systemd").exists());
        /* SAFETY: geteuid has no preconditions */
        let root = unsafe { libc::geteuid() } == 0;
        let system_bus = Path::new("/run/systemd/system").exists();

        on_path("systemd-run", std::env::var_os("PATH"))
            .then(|| pick_manager(root, user_bus, system_bus))
            .flatten()
    }

    pub fn detect(run_id: RunId) -> Option<Self> {
        Self::detect_manager().map(|manager| Self::new(manager, run_id))
    }

    /* exec in place: the scope adds no process */
    pub fn wrap(&self) -> Vec<OsString> {
        let mut argv = vec!["systemd-run".into(), "--scope".into(), "--quiet".into()];

        argv.extend(self.manager_flag());
        argv.extend(["--collect".into(), format!("--unit={}", self.unit).into()]);
        argv.push("--".into());

        argv
    }

    pub fn stop_argv(&self) -> Vec<OsString> {
        let mut argv = vec!["systemctl".into()];

        argv.extend(self.manager_flag());
        argv.extend([
            "kill".into(),
            "--signal=SIGKILL".into(),
            format!("{}.scope", self.unit).into(),
        ]);

        argv
    }

    /* a tool that left the group still ends with the scope */
    pub async fn stop(&self) -> Result<(), String> {
        let output = run(&self.stop_argv(), BOUND).await?;

        judged(&output.status).map_err(|error| format!("{error} ({})", self.unit))
    }

    fn manager_flag(&self) -> Option<OsString> {
        self.manager.flag()
    }
}

impl ScopeManager {
    pub fn flag(self) -> Option<OsString> {
        (self == Self::User).then(|| "--user".into())
    }
}

fn on_path(program: &str, path: Option<OsString>) -> bool {
    path.is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(manager: ScopeManager) -> Scope {
        Scope {
            manager,
            unit: "markhor-cursor-r1".to_owned(),
        }
    }

    fn text(argv: Vec<OsString>) -> Vec<String> {
        argv.into_iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_user_server_uses_the_user_manager_and_root_the_system_one() {
        assert_eq!(pick_manager(false, true, true), Some(ScopeManager::User));
        assert_eq!(pick_manager(true, false, true), Some(ScopeManager::System));
        assert_eq!(pick_manager(false, false, true), None);
        assert_eq!(pick_manager(true, true, false), None);
    }

    #[test]
    fn the_scope_wraps_the_launcher_with_one_named_unit() {
        assert_eq!(
            text(scope(ScopeManager::User).wrap()),
            [
                "systemd-run",
                "--scope",
                "--quiet",
                "--user",
                "--collect",
                "--unit=markhor-cursor-r1",
                "--"
            ]
        );
        assert!(!text(scope(ScopeManager::System).wrap()).contains(&"--user".to_owned()));
    }

    #[test]
    fn stop_kills_every_process_in_the_named_scope() {
        assert_eq!(
            text(scope(ScopeManager::User).stop_argv()),
            [
                "systemctl",
                "--user",
                "kill",
                "--signal=SIGKILL",
                "markhor-cursor-r1.scope"
            ]
        );
    }

    #[test]
    fn systemd_run_is_found_only_on_the_path() {
        let dir = tempfile::tempdir().unwrap();

        std::fs::write(dir.path().join("systemd-run"), "").unwrap();

        assert!(on_path("systemd-run", Some(dir.path().into())));
        assert!(!on_path("systemd-run", Some("/nonexistent".into())));
        assert!(!on_path("systemd-run", None));
    }

    #[test]
    fn a_units_name_carries_its_servers_namespace() {
        let unit = Scope::new(ScopeManager::User, RunId::new_v7()).unit;

        assert!(unit.starts_with(&unit_prefix()), "{unit}");
        assert!(unit_prefix().contains(markhor_run_cgroup::namespace()));
    }

    #[test]
    fn nothing_is_wrapped_off_linux() {
        if !cfg!(target_os = "linux") {
            assert_eq!(Scope::detect(RunId::new_v7()), None);
        }
    }
}
