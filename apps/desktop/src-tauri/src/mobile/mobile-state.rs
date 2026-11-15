use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use tauri::Url;

use crate::server::entry::is_shell_entry;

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
    next_generation: u64,
}

/* the one server this app is paired with */
#[derive(Default)]
pub struct MobileState {
    session: Mutex<Session>,
    pub claim: tokio::sync::Mutex<()>,
    pub storage: Mutex<()>,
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
        self.replace(claimed, persist, allow).map(|_| ())
    }

    fn replace(
        &self,
        claimed: Result<Pairing, String>,
        persist: impl FnOnce(&Pairing) -> Result<(), String>,
        allow: impl FnOnce(&Grant) -> Result<(), String>,
    ) -> Result<(Option<Pairing>, u64), String> {
        let pairing = claimed?;
        let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);

        session.next_generation += 1;
        let generation = session.next_generation;

        allow(&Grant {
            origin: pairing.origin.clone(),
            generation,
        })?;
        persist(&pairing)?;
        let previous = (session.pairing.take(), session.generation);

        session.pairing = Some(pairing);
        session.generation = generation;
        Ok(previous)
    }

    pub fn switch(
        &self,
        claimed: Result<Pairing, String>,
        read: impl FnOnce() -> Result<Option<Pairing>, String>,
        mut persist: impl FnMut(Option<&Pairing>) -> Result<(), String>,
        allow: impl FnOnce(&Grant) -> Result<(), String>,
        navigate: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let mut durable = None;
        let (previous, generation) = self.replace(
            claimed,
            |pairing| {
                durable = read()?;
                persist(Some(pairing))
            },
            allow,
        )?;

        if let Err(error) = navigate() {
            let mut session = self.session.lock().unwrap_or_else(PoisonError::into_inner);
            let restored = persist(durable.as_ref());

            session.pairing = previous;
            session.generation = generation;
            restored.map_err(|_| {
                "Cannot restore the previous saved pairing. Retry pairing before restarting."
                    .to_owned()
            })?;
            return Err(error);
        }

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

        if !is_shell_entry(&pairing.origin, page) || !grants.contains(&active) {
            return Err("This page's pairing grant has expired.".to_owned());
        }

        operation(pairing)
    }
}

#[cfg(test)]
#[path = "mobile-state-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mobile-switch-tests.rs"]
mod switch_tests;
