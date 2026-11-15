use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use markhor_contract::page_link::PAGE_LINK_LIFE_SECS;

use crate::access::rate_limit::RateLimiter;
use crate::access::rate_limit_keyed::KeyedLimiter;
use crate::access::token::random_hex;
use crate::pages::frame_tickets::FrameTickets;
use crate::sync::poison_lock::lock;

pub const LIFE: Duration = Duration::from_secs(PAGE_LINK_LIFE_SECS);
/* renewals stop here, as media links do */
pub const MAX_LIFE: Duration = Duration::from_secs(12 * 60 * 60);
pub const MAX_PER_CHAT: usize = 8;
pub const MAX_LINKS: usize = 64;
const ID_BYTES: usize = 16;
const MISSES_PER_MINUTE: f64 = 30.0;

/* the file is re-opened on every read */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageTarget {
    pub conversation_id: String,
    pub path: PathBuf,
    pub folder: PathBuf,
}

struct Entry {
    target: PageTarget,
    born: Instant,
    expires: Instant,
}

impl Entry {
    fn live(&self, now: Instant) -> bool {
        now < self.expires
    }
}

pub struct PageLinks {
    entries: Mutex<HashMap<String, Entry>>,
    pub reads: RateLimiter,
    pub misses: RateLimiter,
    /* per device; not the shared mutation bucket */
    pub renewals: KeyedLimiter,
    pub tickets: FrameTickets,
}

impl Default for PageLinks {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
            reads: RateLimiter::new(),
            misses: RateLimiter::per_minute(MISSES_PER_MINUTE),
            renewals: KeyedLimiter::new(),
            tickets: FrameTickets::default(),
        }
    }
}

fn soonest<'a>(entries: impl Iterator<Item = (&'a String, &'a Entry)>) -> Option<String> {
    entries
        .min_by_key(|(_, entry)| entry.expires)
        .map(|(key, _)| key.clone())
}

/* the chat's own soonest first, then anyone's */
fn make_room(entries: &mut HashMap<String, Entry>, chat: &str) {
    let mine = || {
        entries
            .iter()
            .filter(|(_, entry)| entry.target.conversation_id == chat)
    };

    if mine().count() >= MAX_PER_CHAT
        && let Some(key) = soonest(mine())
    {
        entries.remove(&key);
    }

    if entries.len() >= MAX_LINKS
        && let Some(key) = soonest(entries.iter())
    {
        entries.remove(&key);
    }
}

impl PageLinks {
    pub fn mint(&self, target: PageTarget, now: Instant) -> Result<String, String> {
        let id = random_hex(ID_BYTES)?;
        let mut entries = lock(&self.entries);

        entries.retain(|_, entry| entry.live(now));
        make_room(&mut entries, &target.conversation_id);
        entries.insert(
            id.clone(),
            Entry {
                target,
                born: now,
                expires: now + LIFE,
            },
        );

        Ok(id)
    }

    /* reads never extend a link */
    pub fn find(&self, id: &str, now: Instant) -> Option<PageTarget> {
        let mut entries = lock(&self.entries);

        entries.retain(|_, entry| entry.live(now));

        entries.get(id).map(|entry| entry.target.clone())
    }

    /* Some: the target and the seconds left */
    pub fn renew(&self, id: &str, now: Instant) -> Option<(PageTarget, Duration)> {
        let mut entries = lock(&self.entries);

        entries.retain(|_, entry| entry.live(now));

        let entry = entries.get_mut(id)?;

        entry.expires = (now + LIFE).min(entry.born + MAX_LIFE);

        Some((
            entry.target.clone(),
            entry.expires.saturating_duration_since(now),
        ))
    }
}

#[cfg(test)]
#[path = "page-links-tests.rs"]
mod tests;
