use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use tokio::sync::Notify;

use markhor_contract::agent_cli::SignInState;
use markhor_contract::ids::AccountId;

use crate::sync::poison_lock::lock;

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

/* longer probes wait for a later list */
const SETTLE_LIMIT: Duration = Duration::from_secs(20);

/* accounts whose probe is running now */
#[derive(Default)]
pub struct InFlight {
    ids: Mutex<HashSet<AccountId>>,
    done: Notify,
}

impl InFlight {
    /* false when a probe already holds it */
    pub fn claim(&self, id: AccountId) -> bool {
        lock(&self.ids).insert(id)
    }

    /* true when that was the last probe */
    pub fn release(&self, id: AccountId) -> bool {
        let idle = {
            let mut ids = lock(&self.ids);

            ids.remove(&id);
            ids.is_empty()
        };

        self.done.notify_waiters();

        idle
    }

    /* returns when no probe runs */
    pub async fn settled(&self) {
        let wait = async {
            loop {
                let released = self.done.notified();

                tokio::pin!(released);
                released.as_mut().enable();

                if lock(&self.ids).is_empty() {
                    return;
                }

                released.await;
            }
        };

        /* limit hit: list shows what is known */
        if tokio::time::timeout(SETTLE_LIMIT, wait).await.is_err() {
            tracing::debug!("account probes still running at the settle limit");
        }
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

    #[test]
    fn a_probe_is_claimed_once_until_it_is_released() {
        let flight = InFlight::default();
        let id = AccountId::new_v7();

        assert!(flight.claim(id));
        assert!(!flight.claim(id));

        assert!(flight.release(id));
        assert!(flight.claim(id));
    }
}
