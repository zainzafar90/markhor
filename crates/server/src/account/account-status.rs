use std::collections::HashMap;
use std::sync::Mutex;

use markhor_contract::agent_cli::SignInState;
use markhor_contract::ids::AccountId;

use crate::sync::poison_lock::lock;

/* what the CLI's own status command last said for one folder */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatus {
    pub sign_in: SignInState,
    pub signed_in_as: Option<String>,
    pub checked_at: String,
}

/* memory only: a restart asks the CLI again */
#[derive(Default)]
pub struct StatusCache {
    entries: Mutex<HashMap<AccountId, AccountStatus>>,
}

impl StatusCache {
    pub fn get(&self, id: AccountId) -> Option<AccountStatus> {
        lock(&self.entries).get(&id).cloned()
    }

    /* the status it replaced */
    pub fn put(&self, id: AccountId, status: AccountStatus) -> Option<AccountStatus> {
        lock(&self.entries).insert(id, status)
    }

    pub fn forget(&self, id: AccountId) {
        lock(&self.entries).remove(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(sign_in: SignInState) -> AccountStatus {
        AccountStatus {
            sign_in,
            signed_in_as: None,
            checked_at: "2026-10-26T00:00:00.000Z".to_owned(),
        }
    }

    #[test]
    fn put_hands_back_what_it_replaced_and_forget_clears_it() {
        let cache = StatusCache::default();
        let id = AccountId::new_v7();

        assert_eq!(cache.put(id, status(SignInState::SignedIn)), None);
        assert_eq!(
            cache.put(id, status(SignInState::SignedOut)),
            Some(status(SignInState::SignedIn))
        );

        cache.forget(id);
        assert_eq!(cache.get(id), None);
    }
}
