use std::path::Path;
use std::sync::Mutex;

use crate::shell::settings::{self, DesktopSettings};
use crate::sync::poison_lock::lock;

static WRITER: Mutex<()> = Mutex::new(());

/* one writer at a time; no lost updates */
pub fn update<T>(
    path: &Path,
    change: impl FnOnce(&mut DesktopSettings) -> Result<T, String>,
) -> Result<T, String> {
    let _writer = lock(&WRITER);
    let mut loaded = settings::load(path)?;
    let done = change(&mut loaded)?;

    settings::validate(&loaded)?;
    settings::save(path, &loaded)?;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::settings::SavedServer;

    #[test]
    fn parallel_updates_all_land() {
        let dir = std::env::temp_dir().join(format!("markhor-update-{}", std::process::id()));
        let path = dir.join(settings::SETTINGS_FILE);
        let workers: Vec<_> = (0..12)
            .map(|index| {
                let path = path.clone();

                std::thread::spawn(move || {
                    update(&path, |loaded| {
                        loaded.servers.push(SavedServer {
                            name: format!("s{index}"),
                            url: format!("http://127.0.0.1:{}", 8000 + index),
                        });
                        Ok(())
                    })
                })
            })
            .collect();

        for worker in workers {
            assert_eq!(worker.join().ok(), Some(Ok(())));
        }

        assert_eq!(settings::load(&path).map(|item| item.servers.len()), Ok(13));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_refused_change_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("markhor-update-no-{}", std::process::id()));
        let path = dir.join(settings::SETTINGS_FILE);
        let result: Result<(), String> = update(&path, |_| Err("no".to_owned()));

        assert_eq!(result, Err("no".to_owned()));
        assert_eq!(settings::load(&path).map(|item| item.servers.len()), Ok(1));
        let _ = std::fs::remove_dir_all(dir);
    }
}
