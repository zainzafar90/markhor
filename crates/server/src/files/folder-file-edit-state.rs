use zenro_contract::folder_files::{FileEdit, ReadOnlyReason};

/* policy outranks content: the reason says what to change first */
pub fn file_edit(
    reference_root: bool,
    edits_enabled: bool,
    content: Option<ReadOnlyReason>,
) -> FileEdit {
    let reason = if reference_root {
        Some(ReadOnlyReason::ReferenceRoot)
    } else if !edits_enabled {
        Some(ReadOnlyReason::EditsDisabled)
    } else {
        content
    };

    match reason {
        Some(reason) => FileEdit::ReadOnly { reason },
        None => FileEdit::Editable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clean_file_in_the_chat_folder_is_editable() {
        assert_eq!(file_edit(false, true, None), FileEdit::Editable);
    }

    #[test]
    fn a_reference_folder_is_read_only_whatever_else_is_true() {
        assert_eq!(
            file_edit(true, false, Some(ReadOnlyReason::Binary)),
            FileEdit::ReadOnly {
                reason: ReadOnlyReason::ReferenceRoot
            }
        );
    }

    #[test]
    fn the_switch_outranks_the_content_reason() {
        assert_eq!(
            file_edit(false, false, Some(ReadOnlyReason::Symlink)),
            FileEdit::ReadOnly {
                reason: ReadOnlyReason::EditsDisabled
            }
        );
    }

    #[test]
    fn a_content_reason_shows_when_edits_are_allowed() {
        assert_eq!(
            file_edit(false, true, Some(ReadOnlyReason::MixedLineEndings)),
            FileEdit::ReadOnly {
                reason: ReadOnlyReason::MixedLineEndings
            }
        );
    }
}
