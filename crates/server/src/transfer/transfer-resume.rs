use markhor_contract::transfer_inbox::{InboxState, StagedFile};
use markhor_contract::transfer_steps::FILE_CHUNK_BYTES;

use crate::transfer::files::FileName;

#[derive(Debug, PartialEq, Eq)]
pub enum Resume {
    Finish,
    Cancelled,
    /* copy applied, refuses more data; only commit left */
    Commit,
    Copy,
}

pub fn resume_from(target: InboxState) -> Resume {
    match target {
        InboxState::Committed => Resume::Finish,
        InboxState::Aborted => Resume::Cancelled,
        InboxState::Applied => Resume::Commit,
        InboxState::Absent | InboxState::Staged => Resume::Copy,
    }
}

/* resend the tail chunk; the hash verifies */
pub fn resume_offset(held: Option<u64>, size: u64) -> u64 {
    match held {
        Some(held) if held == size => size,
        Some(held) if held < size => held / FILE_CHUNK_BYTES * FILE_CHUNK_BYTES,
        _ => 0,
    }
}

pub fn held_size(files: &[StagedFile], name: FileName) -> Option<u64> {
    let wanted = name.text();

    files
        .iter()
        .find(|file| file.name == wanted)
        .map(|file| file.size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resumed_file_restarts_at_the_last_whole_chunk_the_target_holds() {
        let size = 5 * FILE_CHUNK_BYTES + 10;

        assert_eq!(resume_offset(None, size), 0);
        assert_eq!(resume_offset(Some(0), size), 0);
        assert_eq!(resume_offset(Some(FILE_CHUNK_BYTES - 1), size), 0);
        assert_eq!(
            resume_offset(Some(3 * FILE_CHUNK_BYTES), size),
            3 * FILE_CHUNK_BYTES
        );
        assert_eq!(
            resume_offset(Some(3 * FILE_CHUNK_BYTES + 7), size),
            3 * FILE_CHUNK_BYTES
        );
        assert_eq!(resume_offset(Some(size), size), size);
        assert_eq!(resume_offset(Some(size + 1), size), 0);
    }

    #[test]
    fn held_sizes_are_found_by_transfer_file_name() {
        let files = vec![StagedFile {
            name: "patch".to_owned(),
            size: 9,
        }];

        assert_eq!(held_size(&files, FileName::Patch), Some(9));
        assert_eq!(held_size(&[], FileName::Patch), None);
    }

    #[test]
    fn an_applied_inbox_goes_straight_to_commit_instead_of_being_restaged() {
        assert_eq!(resume_from(InboxState::Applied), Resume::Commit);
        assert_eq!(resume_from(InboxState::Committed), Resume::Finish);
        assert_eq!(resume_from(InboxState::Aborted), Resume::Cancelled);
        assert_eq!(resume_from(InboxState::Staged), Resume::Copy);
        assert_eq!(resume_from(InboxState::Absent), Resume::Copy);
    }
}
