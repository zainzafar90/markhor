use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use markhor_contract::ids::ConversationId;
use uuid::Uuid;

use crate::sync::poison_lock::lock;

/* the page beats every 30s while visible */
pub const PRESENCE_TTL: Duration = Duration::from_secs(75);

/* nil window id for old reports */
type Key = (Uuid, Uuid);

/* memory only; a restart forgets presence */
#[derive(Default)]
pub struct Presence {
    views: Mutex<HashMap<Key, (ConversationId, Instant)>>,
}

impl Presence {
    /* None: this window is hidden or elsewhere */
    pub fn report(
        &self,
        subscription: Uuid,
        window: Uuid,
        viewing: Option<ConversationId>,
        now: Instant,
    ) {
        let mut views = self.lock();

        views.retain(|_, (_, seen)| fresh(*seen, now));

        match viewing {
            Some(conversation) => {
                views.insert((subscription, window), (conversation, now));
            }
            None => {
                views.remove(&(subscription, window));
            }
        }
    }

    /* every window of the subscription is gone */
    pub fn forget(&self, subscription: Uuid) {
        self.lock().retain(|(owner, _), _| *owner != subscription);
    }

    /* a stale beat counts as away */
    pub fn is_viewing(
        &self,
        subscription: Uuid,
        conversation: ConversationId,
        now: Instant,
    ) -> bool {
        self.lock().iter().any(|((owner, _), (viewing, seen))| {
            *owner == subscription && *viewing == conversation && fresh(*seen, now)
        })
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Key, (ConversationId, Instant)>> {
        lock(&self.views)
    }
}

fn fresh(seen: Instant, now: Instant) -> bool {
    now.saturating_duration_since(seen) < PRESENCE_TTL
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Uuid = Uuid::nil();

    #[test]
    fn the_device_looking_at_the_chat_is_skipped_but_others_are_not() {
        let presence = Presence::default();
        let (phone, laptop) = (Uuid::now_v7(), Uuid::now_v7());
        let (chat, other) = (ConversationId::new_v7(), ConversationId::new_v7());
        let now = Instant::now();

        presence.report(phone, WINDOW, Some(chat), now);
        presence.report(laptop, WINDOW, Some(other), now);

        assert!(presence.is_viewing(phone, chat, now));
        assert!(!presence.is_viewing(laptop, chat, now));
    }

    #[test]
    fn hiding_the_page_or_a_missed_beat_makes_the_device_notifiable_again() {
        let presence = Presence::default();
        let (phone, tablet) = (Uuid::now_v7(), Uuid::now_v7());
        let chat = ConversationId::new_v7();
        let now = Instant::now();

        presence.report(phone, WINDOW, Some(chat), now);
        presence.report(phone, WINDOW, None, now);
        presence.report(tablet, WINDOW, Some(chat), now);

        assert!(!presence.is_viewing(phone, chat, now));
        assert!(!presence.is_viewing(tablet, chat, now + PRESENCE_TTL));
    }

    #[test]
    fn one_window_going_away_does_not_hide_a_sibling_window() {
        let presence = Presence::default();
        let phone = Uuid::now_v7();
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        let chat = ConversationId::new_v7();
        let now = Instant::now();

        presence.report(phone, first, Some(chat), now);
        presence.report(phone, second, Some(chat), now);
        presence.report(phone, first, None, now);

        assert!(presence.is_viewing(phone, chat, now));

        presence.report(phone, second, None, now);

        assert!(!presence.is_viewing(phone, chat, now));
    }

    #[test]
    fn forgetting_a_subscription_drops_every_window() {
        let presence = Presence::default();
        let phone = Uuid::now_v7();
        let chat = ConversationId::new_v7();
        let now = Instant::now();

        presence.report(phone, Uuid::now_v7(), Some(chat), now);
        presence.report(phone, Uuid::now_v7(), Some(chat), now);
        presence.forget(phone);

        assert!(!presence.is_viewing(phone, chat, now));
    }
}
