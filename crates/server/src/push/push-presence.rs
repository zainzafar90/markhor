use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use uuid::Uuid;
use zenro_contract::ids::ConversationId;

/* the page beats every 30s while visible */
pub const PRESENCE_TTL: Duration = Duration::from_secs(75);

/* memory only; a restart forgets presence */
#[derive(Default)]
pub struct Presence {
    views: Mutex<HashMap<Uuid, (ConversationId, Instant)>>,
}

impl Presence {
    /* None: hidden or on another view */
    pub fn report(&self, subscription: Uuid, viewing: Option<ConversationId>, now: Instant) {
        let mut views = self.lock();

        views.retain(|_, (_, seen)| fresh(*seen, now));

        match viewing {
            Some(conversation) => {
                views.insert(subscription, (conversation, now));
            }
            None => {
                views.remove(&subscription);
            }
        }
    }

    /* a stale beat counts as away */
    pub fn is_viewing(
        &self,
        subscription: Uuid,
        conversation: ConversationId,
        now: Instant,
    ) -> bool {
        self.lock()
            .get(&subscription)
            .is_some_and(|(viewing, seen)| *viewing == conversation && fresh(*seen, now))
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, (ConversationId, Instant)>> {
        match self.views.lock() {
            Ok(views) => views,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

fn fresh(seen: Instant, now: Instant) -> bool {
    now.saturating_duration_since(seen) < PRESENCE_TTL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_device_looking_at_the_chat_is_skipped_but_others_are_not() {
        let presence = Presence::default();
        let (phone, laptop) = (Uuid::now_v7(), Uuid::now_v7());
        let (chat, other) = (ConversationId::new_v7(), ConversationId::new_v7());
        let now = Instant::now();

        presence.report(phone, Some(chat), now);
        presence.report(laptop, Some(other), now);

        assert!(presence.is_viewing(phone, chat, now));
        assert!(!presence.is_viewing(laptop, chat, now));
    }

    #[test]
    fn hiding_the_page_or_a_missed_beat_makes_the_device_notifiable_again() {
        let presence = Presence::default();
        let (phone, tablet) = (Uuid::now_v7(), Uuid::now_v7());
        let chat = ConversationId::new_v7();
        let now = Instant::now();

        presence.report(phone, Some(chat), now);
        presence.report(phone, None, now);
        presence.report(tablet, Some(chat), now);

        assert!(!presence.is_viewing(phone, chat, now));
        assert!(!presence.is_viewing(tablet, chat, now + PRESENCE_TTL));
    }
}
