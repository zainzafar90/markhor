use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "drafts.json";
const COALESCE: Duration = Duration::from_millis(300);
const RETRY: Duration = Duration::from_secs(2);

pub type Map = HashMap<String, String>;

#[derive(Default)]
pub struct State {
    pub map: Option<Map>,
    pub dirty: bool,
    pub closed: bool,
    pub generation: u64,
    pub problem: Option<String>,
    /* last background write failed; the draft stays dirty */
    pub unsaved: Option<String>,
}

pub type Announce = Arc<dyn Fn() + Send + Sync>;

pub struct Inner {
    pub dir: String,
    pub state: Mutex<State>,
    pub wake: Condvar,
    /* told when the save problem appears or clears */
    pub announce: Mutex<Option<Announce>>,
}

impl Inner {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn loaded<'a>(&self, state: &'a mut State) -> &'a mut Map {
        if state.map.is_none() {
            state.map = Some(match read_json::<Map>(&self.dir, FILE) {
                Ok(found) => found.unwrap_or_default(),
                Err(error) => {
                    state.problem = Some(error.to_string());

                    Map::new()
                }
            });
        }

        state.map.get_or_insert_with(Map::new)
    }

    pub fn announce(&self) {
        let told = self
            .announce
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();

        if let Some(told) = told {
            told();
        }
    }

    pub fn write_now(&self, state: &mut State) -> Result<(), CoreError> {
        if !state.dirty || self.dir.is_empty() {
            state.dirty = false;

            return Ok(());
        }

        /* a file that could not be read is never overwritten */
        if state.problem.is_some() {
            return Err(CoreError::Storage {
                transient: false,
                reason: "the saved drafts are unreadable and were kept".to_owned(),
            });
        }

        let map = state.map.clone().unwrap_or_default();

        match write_json(&self.dir, FILE, &map) {
            Ok(()) => {
                state.dirty = false;

                if state.unsaved.take().is_some() {
                    self.announce();
                }

                Ok(())
            }
            Err(error) => {
                let first = state.unsaved.is_none();

                state.unsaved = Some(error.to_string());

                if first {
                    self.announce();
                }

                Err(error)
            }
        }
    }

    pub fn run(&self) {
        let mut state = self.state();

        loop {
            while !state.dirty && !state.closed {
                state = self
                    .wake
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }

            if state.closed {
                let _ = self.write_now(&mut state);

                return;
            }

            let pause = if state.unsaved.is_some() {
                RETRY
            } else {
                COALESCE
            };

            drop(state);
            std::thread::sleep(pause);
            state = self.state();

            let first = state.unsaved.is_none();

            if let Err(error) = self.write_now(&mut state)
                && first
            {
                tracing::warn!(class = error.class(), "could not save drafts");
            }
        }
    }
}
