use std::path::Path;
use std::sync::Mutex;

use markhor_contract::published_theme::PublishedThemeBody;
use serde::{Deserialize, Serialize};

use crate::access::private_file::{read_private_json, write_private_json};
use crate::op_error::OpError;
use crate::theme::published_check::check_theme;

const FILE: &str = "published-theme.json";

/* one save at a time */
static SAVING: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    theme: Option<PublishedThemeBody>,
}

/* no file: nothing published */
pub fn read_published(data_dir: &Path) -> Result<Option<PublishedThemeBody>, OpError> {
    let saved: Option<Saved> = read_private_json(&data_dir.join(FILE)).map_err(|error| {
        tracing::error!(%error, "published theme unreadable");

        OpError::Persistence("the published theme could not be read".to_owned())
    })?;
    let theme = saved.and_then(|saved| saved.theme);

    if let Some(theme) = &theme {
        check_theme(theme).map_err(|error| {
            tracing::error!(?error, "published theme file is invalid");

            OpError::Persistence("the published theme file is invalid".to_owned())
        })?;
    }

    Ok(theme)
}

pub fn write_published(data_dir: &Path, theme: Option<PublishedThemeBody>) -> Result<(), OpError> {
    if let Some(theme) = &theme {
        check_theme(theme)?;
    }

    let _saving = SAVING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    write_private_json(&data_dir.join(FILE), &Saved { theme }).map_err(|error| {
        tracing::error!(%error, "published theme not saved");

        OpError::Persistence("the published theme could not be saved".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use markhor_contract::published_theme::{THEME_ROLE_NAMES, ThemeScheme};

    use super::*;

    fn theme() -> PublishedThemeBody {
        PublishedThemeBody {
            label: "Dusk".to_owned(),
            scheme: ThemeScheme::Light,
            colors: THEME_ROLE_NAMES
                .iter()
                .map(|role| ((*role).to_owned(), "#fff".to_owned()))
                .collect(),
        }
    }

    #[test]
    fn nothing_is_published_until_saved_and_clearing_works() {
        let dir = tempfile::tempdir().unwrap();

        assert_eq!(read_published(dir.path()).unwrap(), None);

        write_published(dir.path(), Some(theme())).unwrap();
        assert_eq!(read_published(dir.path()).unwrap(), Some(theme()));

        write_published(dir.path(), None).unwrap();
        assert_eq!(read_published(dir.path()).unwrap(), None);
    }

    #[test]
    fn an_invalid_theme_is_not_written() {
        let dir = tempfile::tempdir().unwrap();
        let mut bad = theme();

        bad.colors.insert("bg".to_owned(), "red".to_owned());

        assert!(write_published(dir.path(), Some(bad)).is_err());
        assert!(!dir.path().join(FILE).exists());
    }

    #[test]
    fn a_corrupt_file_is_an_error_not_nothing() {
        let dir = tempfile::tempdir().unwrap();

        write_published(dir.path(), Some(theme())).unwrap();
        std::fs::write(dir.path().join(FILE), "{").unwrap();

        assert!(read_published(dir.path()).is_err());
    }
}
