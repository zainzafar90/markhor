use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use markhor_contract::media_link::MEDIA_LINK_IDLE_SECS;

use crate::access::rate_limit::RateLimiter;
use crate::access::token::random_hex;
use crate::sync::poison_lock::lock;

const IDLE: Duration = Duration::from_secs(MEDIA_LINK_IDLE_SECS);
/* even a playing link ends here */
pub const MAX_LIFE: Duration = Duration::from_secs(12 * 60 * 60);
pub const MAX_LINKS: usize = 256;
const ID_BYTES: usize = 16;
const MISSES_PER_MINUTE: f64 = 30.0;

/* re-resolved on every read */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaTarget {
    pub conversation_id: String,
    pub path: String,
    pub root_id: Option<String>,
    pub real_file: (u64, u64),
}

struct Entry {
    target: MediaTarget,
    born: Instant,
    idle_until: Instant,
}

impl Entry {
    fn live(&self, now: Instant) -> bool {
        now < self.idle_until && now < self.born + MAX_LIFE
    }
}

pub struct MediaLinks {
    entries: Mutex<HashMap<String, Entry>>,
    pub limiter: RateLimiter,
    pub misses: RateLimiter,
}

impl Default for MediaLinks {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
            limiter: RateLimiter::new(),
            misses: RateLimiter::per_minute(MISSES_PER_MINUTE),
        }
    }
}

pub fn is_link_id(text: &str) -> bool {
    text.len() == ID_BYTES * 2
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

impl MediaLinks {
    pub fn mint(&self, target: MediaTarget, now: Instant) -> Result<String, String> {
        let id = random_hex(ID_BYTES)?;
        let mut entries = lock(&self.entries);

        entries.retain(|_, entry| entry.live(now));

        if entries.len() >= MAX_LINKS {
            let stalest = entries
                .iter()
                .min_by_key(|(_, entry)| entry.idle_until)
                .map(|(key, _)| key.clone());

            if let Some(key) = stalest {
                entries.remove(&key);
            }
        }

        entries.insert(
            id.clone(),
            Entry {
                target,
                born: now,
                idle_until: now + IDLE,
            },
        );

        Ok(id)
    }

    /* each read keeps a playing link alive */
    pub fn find(&self, id: &str, now: Instant) -> Option<MediaTarget> {
        let mut entries = lock(&self.entries);

        entries.retain(|_, entry| entry.live(now));

        let entry = entries.get_mut(id)?;

        entry.idle_until = now + IDLE;

        Some(entry.target.clone())
    }
}

#[cfg(test)]
#[path = "folder-file-media-links-tests.rs"]
mod tests;
