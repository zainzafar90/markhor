use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use markhor_contract::preview::TICKET_SECS;
use tokio::sync::watch;

use crate::access::device_token::sha256_hex;
use crate::access::token::random_hex;
pub use crate::preview::access_error::AccessError;
use crate::preview::cookie::SESSION_SECS;
use crate::preview::session_end::SessionEnd;
use crate::sync::poison_lock::lock;

const TOKEN_BYTES: usize = 16;
pub const TICKET_HEX_LEN: usize = TOKEN_BYTES * 2;
const MAX_TICKETS: usize = 32;
const MAX_SESSIONS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub owner: Option<String>,
    pub path: String,
    pub ui_origin: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub owner: Option<String>,
    pub ui_origin: Option<String>,
    pub end: SessionEnd,
}

pub struct Redeemed {
    pub path: String,
    pub cookie_value: String,
}

struct Pending {
    grant: Grant,
    expires: Instant,
}

struct Live {
    session: Session,
    expires: Instant,
    /* dropping this ends every tunnel and stream of the session */
    _end: watch::Sender<()>,
}

#[derive(Default)]
struct State {
    tickets: HashMap<String, Pending>,
    sessions: HashMap<String, Live>,
}

/* only hashes of secrets are kept */
#[derive(Default)]
pub struct SlotAccess {
    state: Mutex<State>,
}

impl SlotAccess {
    fn locked(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    pub fn issue_ticket(&self, grant: Grant, now: Instant) -> Result<String, AccessError> {
        let ticket = random_hex(TOKEN_BYTES).map_err(AccessError::Unusable)?;
        let mut state = self.locked();

        state.tickets.retain(|_, pending| pending.expires > now);

        if state.tickets.len() >= MAX_TICKETS {
            return Err(AccessError::Full);
        }

        state.tickets.insert(
            sha256_hex(&ticket),
            Pending {
                grant,
                expires: now + Duration::from_secs(TICKET_SECS),
            },
        );

        Ok(ticket)
    }

    /* a ticket works once; the browser's old cookie of the same owner is replaced */
    pub fn redeem(
        &self,
        ticket: &str,
        previous: Option<&str>,
        now: Instant,
    ) -> Result<Option<Redeemed>, AccessError> {
        let mut state = self.locked();
        let Some(pending) = state.tickets.remove(&sha256_hex(ticket)) else {
            return Ok(None);
        };

        if pending.expires <= now {
            return Ok(None);
        }

        let cookie_value = random_hex(TOKEN_BYTES).map_err(AccessError::Unusable)?;

        state.sessions.retain(|_, live| live.expires > now);

        if let Some(old) = previous {
            let key = sha256_hex(old);

            if state
                .sessions
                .get(&key)
                .is_some_and(|live| live.session.owner == pending.grant.owner)
            {
                state.sessions.remove(&key);
            }
        }

        if state.sessions.len() >= MAX_SESSIONS {
            return Err(AccessError::Full);
        }

        let (_end, end) = SessionEnd::new();

        state.sessions.insert(
            sha256_hex(&cookie_value),
            Live {
                session: Session {
                    owner: pending.grant.owner,
                    ui_origin: pending.grant.ui_origin,
                    end,
                },
                expires: now + Duration::from_secs(SESSION_SECS),
                _end,
            },
        );

        Ok(Some(Redeemed {
            path: pending.grant.path,
            cookie_value,
        }))
    }

    pub fn session(&self, cookie_value: &str, now: Instant) -> Option<Session> {
        self.locked()
            .sessions
            .get(&sha256_hex(cookie_value))
            .filter(|live| live.expires > now)
            .map(|live| live.session.clone())
    }

    /* an expired session also ends what it still has open */
    pub fn expire(&self, now: Instant) {
        self.locked().sessions.retain(|_, live| live.expires > now);
    }
}

#[path = "preview-access-owners.rs"]
mod owners;

#[cfg(test)]
#[path = "preview-access-reload-tests.rs"]
mod reload_tests;
#[cfg(test)]
#[path = "preview-access-tests.rs"]
mod tests;
