use std::sync::Arc;
use std::sync::atomic::Ordering;

use markhor_contract::device::PairedDevice;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, PairOutcome};
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_pair::{Fences, choose_slot};
use crate::fleet::fleet_slot::SlotRecord;
use crate::session::session_claim::scrub_all;

impl Fleet {
    pub(crate) async fn place(
        self: &Arc<Self>,
        origin: String,
        device: PairedDevice,
        secrets: Vec<String>,
        mut fences: Fences,
    ) -> Result<PairOutcome, CoreError> {
        let environment_id = device.environment_id.to_string();
        let choice = choose_slot(&self.choice_rows(), &environment_id, &origin);
        let (slot, same_server) = self.slot_for(choice)?;
        let moved_from = slot.record().origin.filter(|old| *old != origin);
        let replaced = same_server && moved_from.is_some();
        let session = slot.client.session.clone();
        let (claimed_origin, token) = (origin.clone(), device.token);
        let held = fences
            .iter()
            .position(|(each, _)| each.id == slot.id)
            .map(|at| fences.swap_remove(at).1);

        slot.client
            .run(async move {
                let fence = match held {
                    Some(fence) => fence,
                    None => session.prepare_claim(&secrets).await?,
                };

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
}
