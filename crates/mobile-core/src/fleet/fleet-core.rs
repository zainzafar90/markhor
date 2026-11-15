use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, ClientConfig};
use crate::ffi::ffi_records_shelf::ShelfRule;
use crate::ffi::ffi_traits::{ClientListener, VaultFactory};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord, list_slots, read_record, slot_dir};
pub(crate) use crate::fleet::fleet_slot_live::Slot;
use crate::fleet::fleet_slot_live::keep_on_disk;
use crate::session::session_pairing_fence::SavedPairing;

pub(crate) struct Fleet {
    pub config: ClientConfig,
    pub vaults: Option<Arc<dyn VaultFactory>>,
    pub outer: Arc<dyn ClientListener>,
    pub slots: Mutex<Vec<Arc<Slot>>>,
    pub adding: tokio::sync::Mutex<()>,
    /* new slots start with the current choice */
    pub shelf: Mutex<ShelfRule>,
}

/* identity lands on disk before the app hears */
pub(crate) struct SlotListener {
    fleet: Weak<Fleet>,
    slot: String,
    outer: Arc<dyn ClientListener>,
}

impl ClientListener for SlotListener {
    fn on_change(&self, scope: ChangeScope) {
        if scope == ChangeScope::Connection
            && let Some(fleet) = self.fleet.upgrade()
        {
            fleet.note_slot(&self.slot);
        }

        self.outer.on_change(scope);
    }
}

impl Fleet {
    pub fn open(
        config: ClientConfig,
        vaults: Arc<dyn VaultFactory>,
        outer: Arc<dyn ClientListener>,
    ) -> Result<Arc<Self>, CoreError> {
        let fleet = Arc::new(Self {
            config,
            vaults: Some(vaults),
            outer,
            slots: Mutex::default(),
            adding: tokio::sync::Mutex::new(()),
            shelf: Mutex::default(),
        });

        for id in list_slots(&fleet.config.cache_dir) {
            match fleet.open_slot(&id) {
                Ok(_) => {}
                Err(error) if id == PRIMARY => return Err(error),
                Err(error) => tracing::warn!(class = error.class(), "could not open a server"),
            }
        }

        Ok(fleet)
    }

    pub(crate) fn listener(self: &Arc<Self>, id: &str) -> Arc<SlotListener> {
        Arc::new(SlotListener {
            fleet: Arc::downgrade(self),
            slot: id.to_owned(),
            outer: self.outer.clone(),
        })
    }

    pub fn open_slot(self: &Arc<Self>, id: &str) -> Result<Arc<Slot>, CoreError> {
        let dir = slot_dir(&self.config.cache_dir, id);

        std::fs::create_dir_all(&dir).map_err(|error| CoreError::Storage {
            transient: true,
            reason: format!("Could not make room for a server: {}", error.kind()),
        })?;

        let listener = self.listener(id);
        let config = ClientConfig {
            cache_dir: dir.clone(),
            ..self.config.clone()
        };
        let vaults = self
            .vaults
            .as_ref()
            .ok_or_else(|| CoreError::internal("a demo fleet has no vaults"))?;
        let client = MarkhorClient::new(config, vaults.vault(id.to_owned()), listener)?;
        client.session.lock().shelf = self.shelf_rule();
        client
            .session
            .keeps_unreadable
            .store(id != PRIMARY, Ordering::SeqCst);

        let record = read_record(&dir);
        let paired = match client.session.saved_state() {
            SavedPairing::Found(_) => true,
            SavedPairing::Missing | SavedPairing::Unreadable => false,
            SavedPairing::Busy => id == PRIMARY || record.origin.is_some(),
        };
        let slot = Arc::new(Slot {
            id: id.to_owned(),
            record: Mutex::new(record),
            dir,
            client,
            paired: AtomicBool::new(paired),
            retired: AtomicBool::new(false),
        });

        self.lock_slots().push(slot.clone());

        Ok(slot)
    }

    pub fn shelf_rule(&self) -> ShelfRule {
        self.shelf
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set_shelf_rule(&self, rule: ShelfRule) {
        *self.shelf.lock().unwrap_or_else(PoisonError::into_inner) = rule.clone();

        for slot in self.all() {
            slot.client.set_shelf_rule(rule.clone());
        }
    }

    pub fn lock_slots(&self) -> std::sync::MutexGuard<'_, Vec<Arc<Slot>>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn all(&self) -> Vec<Arc<Slot>> {
        self.lock_slots().clone()
    }

    pub fn paired(&self) -> Vec<Arc<Slot>> {
        self.all()
            .into_iter()
            .filter(|slot| slot.is_paired())
            .collect()
    }

    pub fn slot(&self, id: &str) -> Option<Arc<Slot>> {
        self.all().into_iter().find(|slot| slot.id == id)
    }

    pub fn origin_of(slot: &Slot) -> Option<String> {
        slot.client
            .session
            .saved_pairing()
            .map(|pairing| pairing.origin)
    }

    /* a change of pairing or identity reaches disk */
    pub fn note_slot(&self, id: &str) {
        let Some(slot) = self.slot(id) else {
            return;
        };

        self.record_slot(&slot);
        self.retire(&slot);
    }

    fn record_slot(&self, slot: &Slot) {
        /* reads sit under the lock settling uses */
        let mut held = slot.record.lock().unwrap_or_else(PoisonError::into_inner);
        let pairing = match slot.client.session.saved_state() {
            SavedPairing::Found(pairing) => Some(pairing),
            SavedPairing::Missing | SavedPairing::Unreadable => None,
            SavedPairing::Busy => return,
        };
        let (environment_id, name) = slot.client.session.server_identity();
        let was_paired = slot.paired.swap(pairing.is_some(), Ordering::SeqCst);

        if was_paired != pairing.is_some() {
            slot.retired.store(was_paired, Ordering::SeqCst);
        }

        let next = match pairing {
            Some(pairing) => SlotRecord {
                environment_id: environment_id.or_else(|| held.environment_id.clone()),
                name: name.or_else(|| held.name.clone()),
                origin: Some(pairing.origin),
            },
            None => SlotRecord::default(),
        };

        if next == *held {
            return;
        }

        keep_on_disk(&slot.dir, &next);
        *held = next;
    }
}
