use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::access::token::random_hex;
use crate::pages::headers::PageMode;
use crate::sync::poison_lock::lock;

/* long enough for the wrapper's child request */
pub const TICKET_LIFE: Duration = Duration::from_secs(30);
pub const MAX_TICKETS: usize = 256;
const TICKET_BYTES: usize = 16;

struct Ticket {
    link: String,
    mode: PageMode,
    expires: Instant,
}

/* content loads once, and only via a wrapper */
#[derive(Default)]
pub struct FrameTickets {
    tickets: Mutex<HashMap<String, Ticket>>,
}

fn drop_oldest(tickets: &mut HashMap<String, Ticket>) {
    let oldest = tickets
        .iter()
        .min_by_key(|(_, ticket)| ticket.expires)
        .map(|(key, _)| key.clone());

    if let Some(key) = oldest {
        tickets.remove(&key);
    }
}

impl FrameTickets {
    pub fn issue(&self, link: &str, mode: PageMode, now: Instant) -> Result<String, String> {
        let key = random_hex(TICKET_BYTES)?;
        let mut tickets = lock(&self.tickets);

        tickets.retain(|_, ticket| now < ticket.expires);

        if tickets.len() >= MAX_TICKETS {
            drop_oldest(&mut tickets);
        }

        tickets.insert(
            key.clone(),
            Ticket {
                link: link.to_owned(),
                mode,
                expires: now + TICKET_LIFE,
            },
        );

        Ok(key)
    }

    /* spent even when it does not match */
    pub fn redeem(&self, key: &str, link: &str, mode: PageMode, now: Instant) -> bool {
        lock(&self.tickets).remove(key).is_some_and(|ticket| {
            now < ticket.expires && ticket.link == link && ticket.mode == mode
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn a_ticket_opens_its_own_link_and_mode_once() {
        let tickets = FrameTickets::default();
        let now = Instant::now();
        let key = tickets.issue(LINK, PageMode::Play, now).unwrap();

        assert_eq!(key.len(), 32);
        assert!(tickets.redeem(&key, LINK, PageMode::Play, now));
        assert!(!tickets.redeem(&key, LINK, PageMode::Play, now));
    }

    #[test]
    fn a_ticket_for_another_link_or_mode_is_refused_and_spent() {
        let tickets = FrameTickets::default();
        let now = Instant::now();
        let other = tickets.issue(LINK, PageMode::Play, now).unwrap();
        let still = tickets.issue(LINK, PageMode::Still, now).unwrap();

        assert!(!tickets.redeem(&other, "ffff", PageMode::Play, now));
        assert!(!tickets.redeem(&other, LINK, PageMode::Play, now));
        assert!(!tickets.redeem(&still, LINK, PageMode::Play, now));
        assert!(!tickets.redeem("", LINK, PageMode::Play, now));
    }

    #[test]
    fn a_ticket_ends_after_its_life() {
        let tickets = FrameTickets::default();
        let now = Instant::now();
        let key = tickets.issue(LINK, PageMode::Play, now).unwrap();

        assert!(!tickets.redeem(&key, LINK, PageMode::Play, now + TICKET_LIFE));
    }

    #[test]
    fn the_store_never_holds_more_than_the_cap() {
        let tickets = FrameTickets::default();
        let now = Instant::now();
        let first = tickets.issue(LINK, PageMode::Play, now).unwrap();

        for step in 1..=MAX_TICKETS {
            tickets
                .issue(
                    LINK,
                    PageMode::Play,
                    now + Duration::from_millis(step as u64),
                )
                .unwrap();
        }

        assert_eq!(lock(&tickets.tickets).len(), MAX_TICKETS);
        assert!(!tickets.redeem(&first, LINK, PageMode::Play, now));
    }
}
