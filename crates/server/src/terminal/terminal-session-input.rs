use markhor_contract::terminal::MAX_INPUT_BYTES;
use tokio::time::Instant;

use crate::terminal::input_limit::{Admission, InputLimit};
use crate::terminal::input_log::{Admit, InputLog, valid_client_id};
use crate::terminal::pty::WriteError;
use crate::terminal::session::Session;

pub(super) struct InputState {
    pub(super) log: InputLog,
    pub(super) limit: InputLimit,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InputOutcome {
    pub applied: bool,
    pub next_seq: u64,
}

#[derive(Debug)]
pub enum InputError {
    BadClient,
    TooLarge,
    Limited { retry_after_ms: u64 },
    TooManyClients,
    /* a retry of a partly typed write must carry the same bytes */
    Changed,
    Ended,
    /* the caller lost access while this write waited its turn */
    Revoked,
    /* the shell is not reading; the outcome is unknown */
    Stalled,
    Io(String),
}

impl Session {
    pub async fn input(
        &self,
        client: &str,
        seq: u64,
        bytes: &[u8],
        still_allowed: impl FnOnce() -> bool,
    ) -> Result<InputOutcome, InputError> {
        if !valid_client_id(client) {
            return Err(InputError::BadClient);
        }

        if bytes.len() > MAX_INPUT_BYTES {
            return Err(InputError::TooLarge);
        }

        /* held across the write so numbers and bytes stay in order */
        let mut state = match self.input.try_lock() {
            Ok(state) => state,
            Err(_) => {
                let state = self.input.lock().await;

                /* access may have ended while this waited behind another write */
                if !still_allowed() {
                    return Err(InputError::Revoked);
                }

                state
            }
        };

        if self.shared.ended.borrow().is_some() {
            return Err(InputError::Ended);
        }

        match state.log.admit(client, seq) {
            Admit::Repeat { next_seq } | Admit::Gap { next_seq } => {
                return Ok(InputOutcome {
                    applied: false,
                    next_seq,
                });
            }
            Admit::TooManyClients => return Err(InputError::TooManyClients),
            Admit::Apply => {}
        }

        let Some(rest) = state.log.remainder(client, bytes) else {
            return Err(InputError::Changed);
        };

        if let Admission::Limited { retry_after_ms } = state.limit.admit(Instant::now(), rest.len())
        {
            return Err(InputError::Limited { retry_after_ms });
        }

        let state = &mut *state;
        let written = self
            .pty
            .write_counted(rest, |count| state.log.took(client, bytes, count))
            .await;

        if let Err(error) = written {
            return Err(match error {
                WriteError::Stalled => InputError::Stalled,
                WriteError::Io(error) => InputError::Io(error.to_string()),
            });
        }

        state.log.applied(client);
        self.shared.touch();

        Ok(InputOutcome {
            applied: true,
            next_seq: seq + 1,
        })
    }
}
