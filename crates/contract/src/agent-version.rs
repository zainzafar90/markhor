use std::collections::HashMap;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AgentVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl AgentVersion {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /* the first x.y.z in a --version line */
    pub fn find(text: &str) -> Option<Self> {
        text.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ','))
            .find_map(|word| Self::parse(word.trim_start_matches(['v', 'V'])))
    }

    fn parse(word: &str) -> Option<Self> {
        let core = word.split(['-', '+']).next()?;
        let mut parts = core.split('.').map(|part| part.parse::<u64>().ok());
        let version = Self::new(parts.next()??, parts.next()??, parts.next()??);

        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for AgentVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/* None: new enough or unknown */
pub fn upgrade_message(
    agent: &str,
    reported: &str,
    minimum: AgentVersion,
    how: &str,
) -> Option<String> {
    let found = AgentVersion::find(reported)?;

    (found < minimum).then(|| {
        format!("{agent} {found} is too old for Zenro. Update to {minimum} or newer ({how}).")
    })
}

type Cache = Mutex<HashMap<(PathBuf, Option<SystemTime>), String>>;

static SEEN: std::sync::LazyLock<Cache> = std::sync::LazyLock::new(Cache::default);

/* `<binary> --version`, cached per path and mtime */
pub fn binary_version(binary: &Path, deadline: Duration) -> Result<String, String> {
    let modified = std::fs::metadata(binary)
        .and_then(|meta| meta.modified())
        .ok();
    let key = (binary.to_path_buf(), modified);

    if let Some(seen) = SEEN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
    {
        return Ok(seen.clone());
    }

    let reported = run_version(binary, deadline)?;

    SEEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key, reported.clone());

    Ok(reported)
}

fn run_version(binary: &Path, deadline: Duration) -> Result<String, String> {
    let mut child = Command::new(binary)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("could not run {} --version: {error}", binary.display()))?;
    let started = Instant::now();

    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < deadline => {
                std::thread::sleep(Duration::from_millis(10))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();

                return Err(format!("{} --version timed out", binary.display()));
            }
            Err(error) => return Err(format!("{} --version: {error}", binary.display())),
        }
    }

    let mut output = String::new();

    if let Some(mut stdout) = child.stdout.take() {
        stdout
            .read_to_string(&mut output)
            .map_err(|error| format!("{} --version output: {error}", binary.display()))?;
    }

    Ok(output.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_found_in_each_agents_wording() {
        let cases = [
            ("2.1.310 (Claude Code)", AgentVersion::new(2, 1, 310)),
            ("codex-cli 0.164.0", AgentVersion::new(0, 164, 0)),
            ("opencode v2.1.4", AgentVersion::new(2, 1, 4)),
            ("1.4.0", AgentVersion::new(1, 4, 0)),
            ("pi 1.5.0-beta.2", AgentVersion::new(1, 5, 0)),
        ];

        for (text, expected) in cases {
            assert_eq!(AgentVersion::find(text), Some(expected), "{text}");
        }

        assert_eq!(AgentVersion::find("no version here"), None);
    }

    #[test]
    fn only_a_known_old_version_asks_for_an_upgrade() {
        let minimum = AgentVersion::new(0, 146, 0);

        assert_eq!(
            upgrade_message("Codex", "codex-cli 0.120.3", minimum, "npm i -g @openai/codex"),
            Some(
                "Codex 0.120.3 is too old for Zenro. Update to 0.146.0 or newer (npm i -g @openai/codex)."
                    .to_owned()
            )
        );
        assert_eq!(
            upgrade_message("Codex", "codex-cli 0.164.0", minimum, "x"),
            None
        );
        assert_eq!(upgrade_message("Codex", "garbled", minimum, "x"), None);
    }
}
