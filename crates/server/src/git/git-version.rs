use std::path::Path;

use tokio::sync::OnceCell;

use crate::git::command::ToolError;
use crate::git::repo::git;

static BATCH_COUNTS: OnceCell<bool> = OnceCell::const_new();

pub fn supports_batch_counts(version: &str) -> bool {
    let Some(version) = version.strip_prefix("git version ") else {
        return false;
    };
    let mut parts = version.split('.');
    let (Some(major), Some(minor)) = (parts.next(), parts.next()) else {
        return false;
    };
    let (Ok(major), Ok(minor)) = (major.parse::<u32>(), minor.parse::<u32>()) else {
        return false;
    };

    (major, minor) >= (2, 41)
}

pub async fn batch_counts_available(dir: &Path) -> Result<bool, ToolError> {
    BATCH_COUNTS
        .get_or_try_init(|| async {
            let version = git(dir, &["--version"]).await?;

            Ok(supports_batch_counts(&version))
        })
        .await
        .copied()
}

#[cfg(test)]
mod tests {
    #[test]
    fn ahead_behind_requires_git_2_41() {
        for (version, expected) in [
            ("git version 2.40.4", false),
            ("git version 2.41.0", true),
            ("git version 2.50.1 (Apple Git-155)", true),
            ("git version 3.0.0", true),
            ("unknown", false),
        ] {
            assert_eq!(super::supports_batch_counts(version), expected);
        }
    }
}
