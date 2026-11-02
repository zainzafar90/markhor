use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::PairOutcome;
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord};
use crate::pair::pair_claim::{claim, credentials};
use crate::pair::pair_link::{PairTarget, parse_pair_target};
use crate::session::session_claim::scrub_all;
use crate::session::session_claim_steps::ClaimFence;
use crate::wire::wire_http::build_client;

/* fences taken before the code is spent */
pub(crate) type Fences = Vec<(Arc<Slot>, ClaimFence)>;

#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    Existing { slot: String, same_server: bool },
    Empty { slot: String },
    New,
}

/* (slot, record, paired); empty slots hold no identity */
pub fn choose_slot(
    slots: &[(String, SlotRecord, bool)],
    environment_id: &str,
    origin: &str,
) -> Choice {
    let paired = || slots.iter().filter(|each| each.2);
    let by_id = paired().find(|each| each.1.environment_id.as_deref() == Some(environment_id));
    let by_origin = paired().find(|each| each.1.origin.as_deref() == Some(origin));

    if let Some(each) = by_id {
        return Choice::Existing {
            slot: each.0.clone(),
            same_server: true,
        };
    }

    if let Some(each) = by_origin {
        return Choice::Existing {
            slot: each.0.clone(),
            same_server: false,
        };
    }

    match slots.iter().find(|each| !each.2) {
        Some(each) => Choice::Empty {
            slot: each.0.clone(),
        },
        None => Choice::New,
    }
}

impl Fleet {
    /* an unreadable server keeps its unsent data */
    fn live_slots(&self) -> Vec<Arc<Slot>> {
        self.all()
            .into_iter()
            .filter(|slot| !slot.retired.load(Ordering::SeqCst))
            .filter(|slot| slot.id == PRIMARY || !slot.client.session.is_unreadable())
            .collect()
    }

    pub(crate) fn choice_rows(&self) -> Vec<(String, SlotRecord, bool)> {
        self.live_slots()
            .iter()
            .map(|slot| {
                let mut record = slot.record();

                record.origin = record.origin.or_else(|| Self::origin_of(slot));

                (slot.id.clone(), record, slot.is_paired())
            })
            .collect()
    }

    pub(crate) fn slot_for(
        self: &Arc<Self>,
        choice: Choice,
    ) -> Result<(Arc<Slot>, bool), CoreError> {
        let missing = || CoreError::internal("a chosen server slot is gone");

        match choice {
            Choice::Existing { slot, same_server } => {
                Ok((self.slot(&slot).ok_or_else(missing)?, same_server))
            }
            Choice::Empty { slot } => Ok((self.slot(&slot).ok_or_else(missing)?, false)),
            Choice::New => Ok((self.open_slot(&uuid::Uuid::now_v7().to_string())?, false)),
        }
    }

    pub async fn add_server(self: Arc<Self>, link: String) -> Result<PairOutcome, CoreError> {
        let _adding = self
            .adding
            .try_lock()
            .map_err(|_| CoreError::invalid("A pairing is already in progress."))?;

        if self.vaults.is_none() {
            return self.add_demo(link).await;
        }

        let target = parse_pair_target(&link, self.config.allow_loopback_http)?;
        let client = build_client(&self.config.user_agent)?;
        let secrets = credentials(&target);

        let spare = self.reserve_spare()?;
        let placed = self.claim_into(&target, &client, secrets).await;
        let used = placed.as_ref().ok().map(|each| each.server_id.as_str());

        if let Some(slot) = spare.filter(|slot| used != Some(slot.id.as_str())) {
            self.discard(&slot);
        }

        placed
    }

    async fn claim_into(
        self: &Arc<Self>,
        target: &PairTarget,
        client: &reqwest::Client,
        secrets: Vec<String>,
    ) -> Result<PairOutcome, CoreError> {
        let fences = self.check_storage(&secrets).await?;
        let device = claim(target, client)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;

        if fences
            .iter()
            .any(|(slot, fence)| !slot.client.session.fence_holds(fence))
        {
            return Err(CoreError::invalid(
                "A server was removed during pairing. Pair again.",
            ));
        }

        self.place(target.origin.clone(), device, secrets, fences)
            .await
    }

    /* a new server's storage exists first */
    fn reserve_spare(self: &Arc<Self>) -> Result<Option<Arc<Slot>>, CoreError> {
        if self.choice_rows().iter().any(|row| !row.2) {
            return Ok(None);
        }

        self.open_slot(&uuid::Uuid::now_v7().to_string()).map(Some)
    }

    /* a storage failure must not spend the code */
    async fn check_storage(&self, secrets: &[String]) -> Result<Fences, CoreError> {
        let mut fences = Vec::new();

        for slot in self.live_slots() {
            let (session, secrets) = (slot.client.session.clone(), secrets.to_vec());
            let fence = slot
                .client
                .run(async move { session.prepare_claim(&secrets).await })
                .await?;

            fences.push((slot, fence));
        }

        Ok(fences)
    }

    async fn add_demo(&self, link: String) -> Result<PairOutcome, CoreError> {
        let slot = self
            .slot(PRIMARY)
            .ok_or_else(|| CoreError::internal("the first server slot is missing"))?;

        slot.client.pair_claim(link).await?;
        self.note_slot(PRIMARY);

        Ok(PairOutcome {
            server_id: PRIMARY.to_owned(),
            replaced: None,
        })
    }

    pub fn remove_server(&self, id: &str) -> Result<(), CoreError> {
        let slot = self
            .slot(id)
            .ok_or_else(|| CoreError::invalid("That server is no longer paired."))?;

        slot.client.unpair()?;
        self.note_slot(id);

        Ok(())
    }
}
