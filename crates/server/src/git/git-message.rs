use markhor_contract::git_status::GitChangedFile;

use crate::op_error::OpError;

const MAX_MESSAGE_CHARS: usize = 10_000;

/* None stays None; blank or huge message refused */
pub fn checked_message(message: Option<String>) -> Result<Option<String>, OpError> {
    let Some(message) = message else {
        return Ok(None);
    };
    let message = message.trim();

    if message.is_empty() || message.chars().count() > MAX_MESSAGE_CHARS {
        return Err(OpError::invalid("message must be 1 to 10000 characters"));
    }

    Ok(Some(message.to_owned()))
}

/* title, blank line, one line per file */
pub fn template_for(title: &str, files: &[GitChangedFile]) -> String {
    let lines: Vec<String> = files
        .iter()
        .map(|file| format!("- {}", file.path))
        .collect();

    format!("{title}\n\n{}", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use markhor_contract::git::DiffFileStatus;

    use super::*;

    #[test]
    fn the_template_matches_the_publish_one() {
        let files = [GitChangedFile {
            path: "a.ts".to_owned(),
            old_path: None,
            status: DiffFileStatus::Modified,
            submodule: false,
        }];

        assert_eq!(template_for("New chat", &files), "New chat\n\n- a.ts");
    }

    #[test]
    fn blank_and_oversized_messages_are_invalid() {
        assert!(checked_message(Some("  ".to_owned())).is_err());
        assert!(checked_message(Some("x".repeat(10_001))).is_err());
        assert_eq!(checked_message(None).unwrap(), None);
        assert_eq!(
            checked_message(Some(" hi \n".to_owned()))
                .unwrap()
                .as_deref(),
            Some("hi")
        );
    }
}
