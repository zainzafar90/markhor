use std::path::Path;

#[derive(Clone, Copy)]
pub enum SendAdmission {
    Queue,
    Refuse,
}

pub fn refuses_send(admission: SendAdmission, held: &Path, folder: &Path) -> bool {
    matches!(admission, SendAdmission::Refuse)
        && (held.starts_with(folder) || folder.starts_with(held))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_restore_and_rewind_locks_allow_queued_sends() {
        for folder in ["/repo", "/repo/child", "/"] {
            assert!(!refuses_send(
                SendAdmission::Queue,
                Path::new("/repo"),
                Path::new(folder)
            ));
        }
    }

    #[test]
    fn moves_renames_reuse_and_removal_refuse_overlapping_sends() {
        for folder in ["/repo", "/repo/child", "/"] {
            assert!(refuses_send(
                SendAdmission::Refuse,
                Path::new("/repo"),
                Path::new(folder)
            ));
        }

        assert!(!refuses_send(
            SendAdmission::Refuse,
            Path::new("/repo"),
            Path::new("/repo-two")
        ));
    }
}
