use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::agent_cli::config::AgentCliConfig;

/* fake CLIs in a temp folder that is the server's whole PATH */
pub struct Fakes {
    pub dir: tempfile::TempDir,
}

impl Fakes {
    pub fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    pub fn install(&self, name: &str, body: &str) -> PathBuf {
        write_script(self.dir.path(), name, body)
    }

    pub fn config(&self) -> AgentCliConfig {
        AgentCliConfig {
            path: Some(self.dir.path().into()),
            overrides: HashMap::new(),
            usual_dirs: Vec::new(),
            probe_limit: Duration::from_secs(5),
            update_limit: Duration::from_secs(20),
        }
    }
}

/* a fresh script can fail ETXTBSY while another thread forks */
pub fn write_script(dir: &Path, name: &str, body: &str) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();

    let path = dir.join(name);

    std::fs::write(
        &path,
        format!("#!/bin/sh\n[ \"$1\" = --rig-ready ] && exit 0\n{body}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    wait_until_runnable(&path);

    path
}

fn wait_until_runnable(path: &Path) {
    for _ in 0..200 {
        let ran = std::process::Command::new(path).arg("--rig-ready").output();

        match ran {
            Err(error) if error.raw_os_error() == Some(libc::ETXTBSY) => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("fake cli cannot run: {error}"),
            Ok(_) => return,
        }
    }

    panic!("fake cli stayed busy");
}

/* a claude that reports a version and the given auth status line */
pub fn claude_body(version: &str, auth: &str) -> String {
    format!(
        "case \"$1\" in\n--version) echo '{version} (Claude Code)';;\nauth) echo '{auth}';;\nesac"
    )
}

pub fn codex_body(version: &str, login: &str) -> String {
    format!(
        "case \"$1\" in\n--version) echo 'codex-cli {version}';;\nlogin) echo '{login}';;\nesac"
    )
}
