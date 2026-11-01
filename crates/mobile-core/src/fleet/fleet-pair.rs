use std::sync::Arc;
use std::sync::atomic::Ordering;

use markhor_contract::device::PairedDevice;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, PairOutcome};
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord};
use crate::pair::pair_claim::{claim, credentials};
use crate::pair::pair_link::parse_pair_target;
use crate::session::session_claim::scrub_all;
use crate::wire::wire_http::build_client;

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
    fn choice_rows(&self) -> Vec<(String, SlotRecord, bool)> {
        self.all()
            .iter()
            .filter(|slot| !slot.retired.load(Ordering::SeqCst))
            .map(|slot| {
                let mut record = slot.record();

                record.origin = record.origin.or_else(|| Self::origin_of(slot));

                (slot.id.clone(), record, slot.is_paired())
            })
            .collect()
    }

    fn slot_for(self: &Arc<Self>, choice: Choice) -> Result<(Arc<Slot>, bool), CoreError> {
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

        self.check_storage(&secrets).await?;

        let removals = self.removals.load(Ordering::SeqCst);
        let device = claim(&target, &client)
            .await
            .map_err(|error| scrub_all(error, &secrets, &[]))?;

        if self.removals.load(Ordering::SeqCst) != removals {
            return Err(CoreError::invalid(
                "A server was removed during pairing. Pair again.",
            ));
        }

        self.place(target.origin, device, secrets).await
    }

    /* a storage failure must not spend the code */
    async fn check_storage(&self, secrets: &[String]) -> Result<(), CoreError> {
        for slot in self.all() {
            let (session, secrets) = (slot.client.session.clone(), secrets.to_vec());

            slot.client
                .run(async move { session.prepare_claim(&secrets).await.map(|_| ()) })
                .await?;
        }

        Ok(())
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

    async fn place(
        self: &Arc<Self>,
        origin: String,
        device: PairedDevice,
        secrets: Vec<String>,
    ) -> Result<PairOutcome, CoreError> {
        let environment_id = device.environment_id.to_string();
        let choice = choose_slot(&self.choice_rows(), &environment_id, &origin);
        let (slot, same_server) = self.slot_for(choice)?;
        let moved_from = slot.record().origin.filter(|old| *old != origin);
        let replaced = same_server && moved_from.is_some();
        let session = slot.client.session.clone();
        let (claimed_origin, token) = (origin.clone(), device.token);

        slot.client
            .run(async move {
                let fence = session.prepare_claim(&secrets).await?;

                session
                    .finish_claim(claimed_origin, token, fence, same_server)
                    .await
                    .map_err(|error| scrub_all(error, &secrets, &[]))
            })
            .await?;

        let name = slot.record().name.filter(|_| same_server);

        self.settle(&slot, environment_id, name, origin);

        Ok(PairOutcome {
            server_id: slot.id.clone(),
            replaced: replaced.then(|| self.name_of(&slot.id)).flatten(),
        })
    }

    fn settle(&self, slot: &Slot, environment_id: String, name: Option<String>, origin: String) {
        let record = SlotRecord {
            environment_id: Some(environment_id),
            name,
            origin: Some(origin),
        };

        slot.save_record(record);
        slot.paired.store(true, Ordering::SeqCst);
        self.outer.on_change(ChangeScope::Connection);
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
