use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use markhor_contract::terminal::{DEFAULT_IDLE_HOURS, MAX_IDLE_HOURS};
use serde::{Deserialize, Serialize};

use crate::access::private_file::{read_private_json, write_private_json};
use crate::op_error::OpError;
use crate::terminal::registry::Terminals;

const FILE: &str = "terminal-settings.json";

/* one save and publish at a time */
static SAVING: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    idle_hours: u32,
}

pub fn check_hours(hours: u32) -> Result<u32, OpError> {
    if (1..=MAX_IDLE_HOURS).contains(&hours) {
        return Ok(hours);
    }

    Err(OpError::invalid(format!(
        "the idle timeout is 1 to {MAX_IDLE_HOURS} hours"
    )))
}

/* no file: the default */
pub fn read_idle_hours(data_dir: &Path) -> Result<u32, OpError> {
    let saved: Option<Saved> = read_private_json(&data_dir.join(FILE)).map_err(|error| {
        tracing::error!(%error, "terminal settings unreadable");

        OpError::Persistence("the terminal settings could not be read".to_owned())
    })?;

    saved.map_or(Ok(DEFAULT_IDLE_HOURS), |saved| {
        check_hours(saved.idle_hours)
    })
}

fn write_idle_hours(data_dir: &Path, hours: u32) -> Result<(), OpError> {
    let idle_hours = check_hours(hours)?;

    write_private_json(&data_dir.join(FILE), &Saved { idle_hours }).map_err(|error| {
        tracing::error!(%error, "terminal settings not saved");

        OpError::Persistence("the terminal settings could not be saved".to_owned())
    })
}

pub fn apply_idle_hours(terminals: &Terminals, data_dir: &Path, hours: u32) -> Result<(), OpError> {
    let _saving = SAVING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    write_idle_hours(data_dir, hours)?;
    terminals.set_idle_limit(idle_limit(hours));

    Ok(())
}

fn idle_limit(hours: u32) -> Duration {
    Duration::from_secs(u64::from(hours) * 3600)
}

/* at start: a bad file stops the server */
pub fn restore(terminals: &Terminals, data_dir: &Path) -> Result<(), OpError> {
    terminals.set_idle_limit(idle_limit(read_idle_hours(data_dir)?));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_file_the_idle_timeout_is_twelve_hours() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(read_idle_hours(dir.path()).unwrap(), 12);
    }

    #[test]
    fn a_saved_timeout_is_read_back() {
        let dir = tempfile::tempdir().unwrap();

        write_idle_hours(dir.path(), 48).unwrap();

        assert_eq!(read_idle_hours(dir.path()).unwrap(), 48);
    }

    #[test]
    fn hours_outside_the_range_are_refused_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();

        for hours in [0, MAX_IDLE_HOURS + 1] {
            assert!(write_idle_hours(dir.path(), hours).is_err(), "{hours}");
        }

        assert!(!dir.path().join(FILE).exists());
    }

    #[test]
    fn a_corrupt_file_is_an_error_not_the_default() {
        let dir = tempfile::tempdir().unwrap();

        write_idle_hours(dir.path(), 5).unwrap();
        std::fs::write(dir.path().join(FILE), "{").unwrap();

        assert!(read_idle_hours(dir.path()).is_err());
    }

    #[tokio::test]
    async fn racing_saves_leave_disk_and_live_limit_equal() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::handle::Store::open(&dir.path().join("m.db"))
            .await
            .unwrap();
        let (_stop, shutdown) = tokio::sync::watch::channel(false);
        let config = crate::terminal::config::TerminalConfig {
            shell: "/bin/sh".into(),
            env: vec![],
            public_bind: false,
        };
        let terminals = Terminals::new(store, shutdown, config);

        let racers: Vec<_> = (0..200u32)
            .map(|n| {
                let hours = n % 48 + 1;
                let (terminals, path) = (terminals.clone(), dir.path().to_path_buf());

                std::thread::spawn(move || apply_idle_hours(&terminals, &path, hours))
            })
            .collect();

        for racer in racers {
            racer.join().unwrap().unwrap();
        }

        let saved = read_idle_hours(dir.path()).unwrap();

        assert_eq!(terminals.idle_limit(), idle_limit(saved));
    }
}
