use tokio::time::Instant;
use zenro_contract::terminal::MAX_INPUT_BYTES;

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
    ) -> Result<InputOutcome, InputError> {
        if !valid_client_id(client) {
            return Err(InputError::BadClient);
        }

        if bytes.len() > MAX_INPUT_BYTES {
            return Err(InputError::TooLarge);
        }

        /* held across the write so numbers and bytes stay in order */
        let mut state = self.input.lock().await;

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
        let taken = bytes.len() - rest.len();

        if let Admission::Limited { retry_after_ms } = state.limit.admit(Instant::now(), rest.len())
        {
            return Err(InputError::Limited { retry_after_ms });
        }

        if let Err(error) = self.pty.write_all(rest).await {
            let (written, failure) = match error {
                WriteError::Stalled { written } => (written, InputError::Stalled),
                WriteError::Io { written, error } => (written, InputError::Io(error.to_string())),
            };

            state.log.partly_taken(client, &bytes[..taken + written]);

            return Err(failure);
        }

        state.log.applied(client);
        self.shared.touch();

        Ok(InputOutcome {
            applied: true,
            next_seq: seq + 1,
        })
    }
}
