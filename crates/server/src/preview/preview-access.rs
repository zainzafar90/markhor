use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use zenro_contract::preview::TICKET_SECS;

use crate::access::device_token::sha256_hex;
use crate::access::token::random_hex;
use crate::preview::cookie::SESSION_SECS;

const TOKEN_BYTES: usize = 16;
pub const TICKET_HEX_LEN: usize = TOKEN_BYTES * 2;
const MAX_TICKETS: usize = 32;
const MAX_SESSIONS: usize = 64;

/* who asked, where to land, and which UI may frame the page */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub owner: Option<String>,
    pub path: String,
    pub ui_origin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub owner: Option<String>,
    pub ui_origin: Option<String>,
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
}

#[derive(Default)]
struct State {
    tickets: HashMap<String, Pending>,
    sessions: HashMap<String, Live>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccessError {
    /* a cap was hit; the caller may retry later */
    Full,
    Unusable(String),
}

impl std::fmt::Display for AccessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Full => f.write_str("the preview sign-in table is full"),
            Self::Unusable(reason) => f.write_str(reason),
        }
    }
}

/* one per slot; only hashes of the secrets are kept */
#[derive(Default)]
pub struct SlotAccess {
    state: Mutex<State>,
}

impl SlotAccess {
    fn locked(&self) -> Result<std::sync::MutexGuard<'_, State>, AccessError> {
        self.state
            .lock()
            .map_err(|_| AccessError::Unusable("the preview sign-in table is unusable".to_owned()))
    }

    pub fn issue_ticket(&self, grant: Grant, now: Instant) -> Result<String, AccessError> {
        let ticket = random_hex(TOKEN_BYTES).map_err(AccessError::Unusable)?;
        let mut state = self.locked()?;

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

    /* single use: a second try, or a late one, gets nothing */
    pub fn redeem(&self, ticket: &str, now: Instant) -> Result<Option<Redeemed>, AccessError> {
        let mut state = self.locked()?;
        let Some(pending) = state.tickets.remove(&sha256_hex(ticket)) else {
            return Ok(None);
        };

        if pending.expires <= now {
            return Ok(None);
        }

        let cookie_value = random_hex(TOKEN_BYTES).map_err(AccessError::Unusable)?;

        state.sessions.retain(|_, live| live.expires > now);

        if state.sessions.len() >= MAX_SESSIONS {
            return Err(AccessError::Full);
        }

        state.sessions.insert(
            sha256_hex(&cookie_value),
            Live {
                session: Session {
                    owner: pending.grant.owner,
                    ui_origin: pending.grant.ui_origin,
                },
                expires: now + Duration::from_secs(SESSION_SECS),
            },
        );

        Ok(Some(Redeemed {
            path: pending.grant.path,
            cookie_value,
        }))
    }

    pub fn session(
        &self,
        cookie_value: &str,
        now: Instant,
    ) -> Result<Option<Session>, AccessError> {
        let state = self.locked()?;

        Ok(state
            .sessions
            .get(&sha256_hex(cookie_value))
            .filter(|live| live.expires > now)
            .map(|live| live.session.clone()))
    }

    /* a revoked device keeps no cookie here */
    pub fn drop_owner(&self, owner: &str) -> Result<usize, AccessError> {
        let mut state = self.locked()?;
        let before = state.sessions.len();
        let theirs = |session: &Session| session.owner.as_deref() == Some(owner);

        state.sessions.retain(|_, live| !theirs(&live.session));
        state
            .tickets
            .retain(|_, pending| pending.grant.owner.as_deref() != Some(owner));

        Ok(before - state.sessions.len())
    }

    pub fn owners(&self) -> Result<Vec<String>, AccessError> {
        let state = self.locked()?;
        let mut owners: Vec<String> = state
            .sessions
            .values()
            .filter_map(|live| live.session.owner.clone())
            .chain(
                state
                    .tickets
                    .values()
                    .filter_map(|each| each.grant.owner.clone()),
            )
            .collect();

        owners.sort();
        owners.dedup();

        Ok(owners)
    }

    pub fn clear(&self) -> Result<(), AccessError> {
        let mut state = self.locked()?;

        state.tickets.clear();
        state.sessions.clear();

        Ok(())
    }
}

#[cfg(test)]
#[path = "preview-access-tests.rs"]
mod tests;
