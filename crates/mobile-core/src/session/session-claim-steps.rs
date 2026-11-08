use std::sync::Arc;

use markhor_contract::reply::EnvironmentInfo;

use crate::cache::cache_file::prove_removable;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::pair::pair_claim::{claim, credentials};
use crate::pair::pair_link::PairTarget;
use crate::pair::pair_record::Pairing;
use crate::session::session_claim::{scrub_all, unwiped};
use crate::session::session_core::Session;
use crate::session::session_pairing_fence::Held;
use crate::wire::wire_http::HttpTransport;

/* read before the claim; a change refuses it */
pub(crate) struct ClaimFence {
    seen: u64,
    found: Option<String>,
    pairing_gen: u64,
}

impl Session {
    /* busy proves nothing; adoption checks again */
    pub(crate) fn fence_holds(&self, fence: &ClaimFence) -> bool {
        match self.held() {
            Some(Held::Busy) => true,
            Some(Held::Saved(saved)) => fence.found.as_ref() == Some(&saved.credential_id),
            _ => fence.found.is_none(),
        }
    }

    /* a resume of the same saved pairing moves only the epoch */
    fn resume_attached(&self, fence: &ClaimFence, seen: u64) -> bool {
        let (epoch, pairing_gen) = {
            let state = self.lock();

            (state.epoch, state.pairing_gen)
        };

        epoch != seen && pairing_gen == fence.pairing_gen && self.vault_credential() == fence.found
    }

    pub(crate) async fn prepare_claim(
        self: &Arc<Self>,
        secrets: &[String],
    ) -> Result<ClaimFence, CoreError> {
        let Some(vault) = self.vault.clone() else {
            return Err(CoreError::internal("this client cannot pair"));
        };
        let (owed, prepared) = (Arc::clone(self), Arc::clone(self));
        let dir = self.options.cache_dir.clone();

        self.blocking(move || owed.settle_owed_wipe())
            .await
            .map_err(unwiped)?;
        self.blocking(move || prepared.prepare_vault(vault.as_ref()))
            .await
            .map_err(|error| scrub_all(error, secrets, &[]))?;

        if !dir.is_empty() {
            self.blocking(move || prove_removable(&dir)).await?;
        }

        let (seen, pairing_gen) = {
            let state = self.lock();

            (state.epoch, state.pairing_gen)
        };

        Ok(ClaimFence {
            seen,
            found: self.vault_credential(),
            pairing_gen,
        })
    }

    pub(crate) async fn finish_claim(
        self: &Arc<Self>,
        origin: String,
        token: String,
        fence: ClaimFence,
        same_server: bool,
    ) -> Result<(), CoreError> {
        let Some(client) = self.client.clone() else {
            return Err(CoreError::internal("this client cannot pair"));
        };
        let pairing = Pairing::new(origin, Some(token.clone()));
        let mut seen = fence.seen;
        let mut tries = 0;

        loop {
            tries += 1;

            let http = HttpTransport::new(client.clone(), pairing.origin.clone(), token.clone());
            let (session, claimed, found) =
                (Arc::clone(self), pairing.clone(), fence.found.clone());
            let adopted = self
                .blocking(move || {
                    session.adopt_from(&claimed, http, seen, found.as_deref(), same_server)
                })
                .await;

            match adopted {
                Ok(()) => break,
                Err(_) if tries == 1 && self.resume_attached(&fence, seen) => {
                    seen = self.lock().epoch;
                }
                Err(error) => return Err(scrub_all(error, &[], &[&token])),
            }
        }

        self.set_connection(ConnectionState::Connecting);
        self.start_stream(false);

        Ok(())
    }

    pub(crate) async fn claim_live(self: &Arc<Self>, target: PairTarget) -> Result<(), CoreError> {
        let _claiming = self
            .claiming
            .try_lock()
            .map_err(|_| CoreError::invalid("A pairing is already in progress."))?;
        let Some(client) = self.client.clone() else {
            return Err(CoreError::internal("this client cannot pair"));
        };
        let secrets = credentials(&target);
        let fence = self.prepare_claim(&secrets).await?;
        let device = claim(&target, &client)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;

        self.finish_claim(target.origin, device.token, fence, false)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))
    }

    /* false: the reply belongs to an old pairing */
    pub(crate) fn note_environment(&self, environment: &EnvironmentInfo, epoch: u64) -> bool {
        let mut state = self.lock();

        if state.epoch != epoch {
            return false;
        }

        state.steer.clone_from(&environment.steer_harnesses);
        state.harnesses.clone_from(&environment.harnesses);
        state.acp_agents.clone_from(&environment.acp_agents);
        state.environment_id = Some(environment.environment_id);
        state.machine_name.clone_from(&environment.machine_name);

        true
    }

    /* environment id and machine name, once known */
    pub(crate) fn server_identity(&self) -> (Option<String>, Option<String>) {
        let state = self.lock();

        (
            state.environment_id.map(|id| id.to_string()),
            state.machine_name.clone(),
        )
    }
}
