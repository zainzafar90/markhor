use markhor_contract::transfer_inbox::InboxState;

/* what a new pass does, by what the target already holds */
#[derive(Debug, PartialEq, Eq)]
pub enum Resume {
    Finish,
    Cancelled,
    /* the copy is applied and refuses more data; only the commit is left */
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_applied_inbox_goes_straight_to_commit_instead_of_being_restaged() {
        assert_eq!(resume_from(InboxState::Applied), Resume::Commit);
        assert_eq!(resume_from(InboxState::Committed), Resume::Finish);
        assert_eq!(resume_from(InboxState::Aborted), Resume::Cancelled);
        assert_eq!(resume_from(InboxState::Staged), Resume::Copy);
        assert_eq!(resume_from(InboxState::Absent), Resume::Copy);
    }
}
