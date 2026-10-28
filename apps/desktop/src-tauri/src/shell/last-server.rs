use std::path::Path;

use tauri::{AppHandle, Manager};

use crate::shell::settings;
use crate::shell::state::Shell;

pub fn remember(app: &AppHandle, origin: &str) {
    let path = app.state::<Shell>().settings_path.clone();

    if let Err(error) = save_last(&path, origin) {
        log::warn!("cannot remember the last server: {error}");
    }
}

fn save_last(path: &Path, origin: &str) -> Result<(), String> {
    let mut loaded = settings::load(path)?;

    if loaded.last_server.as_deref() == Some(origin) {
        return Ok(());
    }

    loaded.last_server = Some(origin.to_owned());
    settings::save(path, &loaded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_origin_is_saved_and_other_settings_stay() {
        let dir = std::env::temp_dir().join(format!("zenro-last-{}", std::process::id()));
        let path = dir.join(settings::SETTINGS_FILE);

        assert_eq!(save_last(&path, "https://box.ts.net"), Ok(()));

        let loaded = settings::load(&path);

        assert_eq!(
            loaded.as_ref().map(|item| item.last_server.as_deref()),
            Ok(Some("https://box.ts.net"))
        );
        assert_eq!(
            loaded.map(|item| item.servers),
            Ok(settings::DesktopSettings::default().servers)
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_broken_settings_file_is_reported_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("zenro-last-bad-{}", std::process::id()));
        let path = dir.join(settings::SETTINGS_FILE);

        assert!(std::fs::create_dir_all(&dir).is_ok());
        assert!(std::fs::write(&path, "{ nope").is_ok());
        assert!(save_last(&path, "https://box.ts.net").is_err());
        assert_eq!(
            std::fs::read_to_string(&path).ok().as_deref(),
            Some("{ nope")
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
