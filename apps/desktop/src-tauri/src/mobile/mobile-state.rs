use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::Url;

#[derive(Clone, Serialize, Deserialize)]
pub struct Pairing {
    pub origin: String,
    pub token: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub origin: String,
    pub generation: u64,
}

#[derive(Default)]
struct Session {
    pairing: Option<Pairing>,
    generation: u64,
}

/* the one server this app is paired with */
#[derive(Default)]
pub struct MobileState {
    session: Mutex<Session>,
    pub claim: tokio::sync::Mutex<()>,
}

impl MobileState {
    pub fn origin(&self) -> Option<String> {
        self.session
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pairing
            .as_ref()
            .map(|pairing| pairing.origin.clone())
    }

    pub fn commit(
        &self,
        claimed: Result<Pairing, String>,
        persist: impl FnOnce(&Pairing) -> Result<(), String>,
        allow: impl FnOnce(&Grant) -> Result<(), String>,
    ) -> Result<(), String> {
        let pairing = claimed?;
        let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);
        let generation = session.generation + 1;

        allow(&Grant {
            origin: pairing.origin.clone(),
            generation,
        })?;
        persist(&pairing)?;
        session.pairing = Some(pairing);
        session.generation = generation;
        Ok(())
    }

    pub fn with_grant<T>(
        &self,
        page: &Url,
        grants: &[Grant],
        operation: impl FnOnce(&mut Pairing) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);
        let generation = session.generation;
        let pairing = session.pairing.as_mut().ok_or("Pair this app first.")?;
        let active = Grant {
            origin: pairing.origin.clone(),
            generation,
        };

        if page.origin().ascii_serialization() != pairing.origin || !grants.contains(&active) {
            return Err("This page's pairing grant has expired.".to_owned());
        }

        operation(pairing)
    }
}

#[cfg(test)]
#[path = "mobile-state-tests.rs"]
mod tests;
