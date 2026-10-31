use std::sync::Arc;
use std::time::Duration;

use crate::cache::cache_snapshot::Snapshot;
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
    /* a stale epoch paints nothing */
    pub fn paint_cache_if(&self, epoch: u64) {
        let Some(pairing) = self.lock().pairing.clone() else {
            return;
        };

        match self.cache.load(&pairing.origin) {
            Ok(Some(snapshot)) => {
                let mut state = self.lock();

                if state.epoch != epoch {
                    tracing::info!(class = "stale_generation", "a stale paint was ignored");

                    return;
                }

                state.chats = snapshot.chats;
                state.facts.projects = snapshot.projects;
                state.updating = true;
                drop(state);
                self.touch();
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(class = error.class(), "could not read the cache"),
        }
    }

    pub fn save_cache(self: &Arc<Self>) {
        let state = self.lock();
        let Some(pairing) = state.pairing.clone() else {
            return;
        };
        let (epoch, revision) = (state.epoch, state.revision);
        let snapshot = Snapshot {
            origin: pairing.origin,
            chats: state.chats.clone(),
            projects: state.facts.projects.clone(),
        };

        drop(state);

        let cache = Arc::clone(&self.cache);

        self.handle.spawn_blocking(move || {
            if let Err(error) = cache.save(epoch, revision, &snapshot) {
                tracing::warn!(class = error.class(), "could not write the cache");
            }
        });
    }

    pub fn stop_stream(&self) {
        self.lock().stop_stream();
    }

    pub fn start_stream(self: &Arc<Self>, warm: bool) {
        let epoch = self.lock().epoch;

        self.start_stream_if(warm, epoch);
    }

    pub fn start_stream_if(self: &Arc<Self>, warm: bool, epoch: u64) {
        let mut state = self.lock();

        if state.epoch != epoch {
            tracing::info!(class = "stale_generation", "a stale stream was ignored");

            return;
        }

        state.stop_stream();

        let task = self.handle.spawn(Arc::clone(self).cycle(warm, state.epoch));

        state.stream = Some(task);
    }

    async fn cold_begin(self: &Arc<Self>) -> Result<Cursor, CoreError> {
        let transport = self.transport()?;
        let environment = self.guard(&transport, reads::environment(&transport).await)?;
        {
            let mut state = self.lock();

            if state.epoch != transport.epoch {
                return Err(crate::session::session_core::stale_pairing());
            }

            state.steer.clone_from(&environment.steer_harnesses);
            state.harnesses.clone_from(&environment.harnesses);
            state.environment_id = Some(environment.environment_id);
        }

        let journal = Journal {
            environment_id: environment.environment_id,
            generation: environment.journal_generation,
        };

        self.lock().invalidate_link();
        self.refresh_all().await?;

        Ok(Cursor {
            journal,
            seq: environment.seq,
        })
    }

    async fn cycle(self: Arc<Self>, warm: bool, epoch: u64) {
        let (mut warm, mut attempt) = (warm, 0u32);

        loop {
            let saved = self.lock().cursor.filter(|_| warm);
            let begun = match saved {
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
                    tracing::debug!(class = error.class(), "connect failed");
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
            let Ok(transport) = self.transport() else {
                return;
            };

            {
                let mut state = self.lock();

                if state.epoch != epoch {
                    return;
                }

                state.cursor = Some(cursor);
            }

            if saved.is_none() {
                self.resync_chats();
            } else {
                self.reload_unloaded_chats();
            }

            let mut source = HttpSource::new(transport.transport);
            let end = run_stream(
                &mut source,
                &LiveEvents(self.clone(), epoch),
                cursor.journal,
                cursor.seq,
            )
            .await;

            match end {
                StreamEnd::Unauthorized => return,
                StreamEnd::Resync => {
                    self.lock().invalidate_link();
                    warm = false;
                }
            }
        }
    }
}
