use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::claude_settings_read::settings_text;
use crate::configured_model::native_settings_files;

/* settings can hold secrets: read this key only */
#[derive(Deserialize)]
struct AvailableOnly {
    #[serde(rename = "availableModels")]
    available_models: Option<Vec<String>>,
}

/* every scope's list joined; empty means no limit */
pub fn native_available_models(cwd: &Path, config_root: Option<&Path>) -> Vec<String> {
    available_from(&native_settings_files(cwd, config_root))
}

fn available_from(files: &[PathBuf]) -> Vec<String> {
    let mut allowed = Vec::new();

    for path in files {
        let Some(text) = settings_text(path) else {
            continue;
        };

        match serde_json::from_str::<AvailableOnly>(&text) {
            Ok(settings) => allowed.extend(settings.available_models.unwrap_or_default()),
            Err(_) => {
                tracing::warn!(path = %path.display(), "claude availableModels unparseable, skipped");
            }
        }
    }

    allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_from_every_file_join_and_bad_files_are_skipped() {
        let dir = tempfile::TempDir::new().unwrap();
        let one = dir.path().join("one.json");
        let two = dir.path().join("two.json");
        let bad = dir.path().join("bad.json");

        std::fs::write(&one, r#"{"availableModels":["opus"],"apiKeyHelper":"x"}"#).unwrap();
        std::fs::write(&two, r#"{"availableModels":["haiku"]}"#).unwrap();
        std::fs::write(&bad, "not json").unwrap();

        let files = [one, bad, two, dir.path().join("missing.json")];

        assert_eq!(available_from(&files), ["opus", "haiku"]);
    }
}
