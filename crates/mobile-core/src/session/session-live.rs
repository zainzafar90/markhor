use std::sync::{Arc, PoisonError};
use std::time::Duration;

use crate::cache::cache_snapshot::{self, Snapshot};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_core::{Cursor, Session};
use crate::session::session_events::LiveEvents;
use crate::stream::stream_http::HttpSource;
use crate::stream::stream_loop::{StreamEnd, run_stream};
use crate::stream::stream_record::Journal;
use crate::wire::wire_api_reads as reads;
use crate::wire::wire_backoff::backoff_delay_ms;

impl Session {
    /* cached cards first, marked updating; the live list replaces them */
    pub fn paint_cache(&self) {
        let (dir, origin) = (&self.options.cache_dir, self.lock().pairing.clone());
        let Some(pairing) = origin.filter(|_| !dir.is_empty()) else {
            return;
        };

        match cache_snapshot::load(dir, &pairing.origin) {
            Ok(Some(snapshot)) => {
                let mut state = self.lock();

                state.chats = snapshot.chats;
                state.facts.projects = snapshot.projects;
                state.updating = true;
                drop(state);
                self.touch();
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "could not read the cache"),
        }
    }

    pub fn save_cache(&self) {
        let dir = self.options.cache_dir.clone();
        let state = self.lock();
        let Some(pairing) = state.pairing.clone().filter(|_| !dir.is_empty()) else {
            return;
        };
        let snapshot = Snapshot {
            origin: pairing.origin,
            chats: state.chats.clone(),
            projects: state.facts.projects.clone(),
        };

        drop(state);
        self.handle.spawn_blocking(move || {
            if let Err(error) = cache_snapshot::save(&dir, &snapshot) {
                tracing::warn!(%error, "could not write the cache");
            }
        });
    }

    pub fn stop_stream(&self) {
        let task = self
            .stream
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();

        if let Some(task) = task {
            task.abort();
        }
    }

    /* warm: reopen from the last seq with no refetch first */
    pub fn start_stream(self: &Arc<Self>, warm: bool) {
        self.stop_stream();

        let session = Arc::clone(self);
        let task = self.handle.spawn(session.cycle(warm));

        *self.stream.lock().unwrap_or_else(PoisonError::into_inner) = Some(task);
    }

    fn cursor(&self) -> Option<Cursor> {
        *self.cursor.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /* environment, then the list, then the stream from the environment's seq */
    async fn cold_begin(self: &Arc<Self>) -> Result<Cursor, CoreError> {
        let transport = self.transport()?;
        let environment = self.guard(reads::environment(&transport).await)?;
        let journal = Journal {
            environment_id: environment.environment_id,
            generation: environment.journal_generation,
        };

        self.lock().confirmed.clear();
        self.refresh_all().await?;

        Ok(Cursor {
            journal,
            seq: environment.seq,
        })
    }

    async fn cycle(self: Arc<Self>, warm: bool) {
        let (mut warm, mut attempt) = (warm, 0u32);

        loop {
            let begun = match self.cursor().filter(|_| warm) {
                Some(cursor) => {
                    self.request_refresh(0);
                    Ok(cursor)
                }
                None => self.cold_begin().await,
            };

            let cursor = match begun {
                Ok(cursor) => cursor,
                Err(CoreError::Unpaired) => return,
                Err(error) => {
                    tracing::debug!(%error, "connect failed");
                    self.set_connection(if attempt >= 3 {
                        ConnectionState::Offline
                    } else {
                        ConnectionState::Reconnecting
                    });
                    tokio::time::sleep(Duration::from_millis(backoff_delay_ms(attempt))).await;
                    attempt += 1;
                    continue;
                }
            };

            attempt = 0;
            *self.cursor.lock().unwrap_or_else(PoisonError::into_inner) = Some(cursor);

            let Ok(transport) = self.transport() else {
                return;
            };
            let mut source = HttpSource::new(transport);
            let end = run_stream(
                &mut source,
                &LiveEvents(self.clone()),
                cursor.journal,
                cursor.seq,
            )
            .await;

            match end {
                StreamEnd::Unauthorized => return,
                StreamEnd::Resync => warm = false,
            }
        }
    }
}
