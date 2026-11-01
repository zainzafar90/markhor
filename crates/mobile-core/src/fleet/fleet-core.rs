use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ChangeScope, ClientConfig, ConnectionState};
use crate::ffi::ffi_traits::{ClientListener, VaultFactory};
use crate::fleet::fleet_slot::{
    PRIMARY, SlotRecord, list_slots, read_record, slot_dir, write_record,
};
use crate::session::session_core::DEMO_ORIGIN;

/* ponytail: empty slots keep two idle threads, drop them if servers churn */
pub(crate) struct Slot {
    pub id: String,
    pub dir: String,
    pub client: Arc<MarkhorClient>,
    pub record: Mutex<SlotRecord>,
    pub paired: AtomicBool,
}

impl Slot {
    pub fn is_paired(&self) -> bool {
        self.paired.load(Ordering::SeqCst)
    }

    pub fn record(&self) -> SlotRecord {
        self.record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /* disk and memory change under one lock */
    pub fn save_record(&self, record: SlotRecord) {
        let mut held = self.record.lock().unwrap_or_else(PoisonError::into_inner);

        keep_on_disk(&self.dir, &record);
        *held = record;
    }

    pub fn connection(&self) -> ConnectionState {
        self.client.connection_state()
    }
}

/* demo slots have no folder */
fn keep_on_disk(dir: &str, record: &SlotRecord) {
    if dir.is_empty() {
        return;
    }

    if let Err(error) = write_record(dir, record) {
        tracing::warn!(class = error.class(), "could not save a server record");
    }
}

pub(crate) struct Fleet {
    pub config: ClientConfig,
    pub vaults: Option<Arc<dyn VaultFactory>>,
    pub outer: Arc<dyn ClientListener>,
    pub slots: Mutex<Vec<Arc<Slot>>>,
    pub adding: tokio::sync::Mutex<()>,
}

/* identity lands on disk before the app hears */
struct SlotListener {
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

    pub fn demo(outer: Arc<dyn ClientListener>, servers: u32) -> Result<Arc<Self>, CoreError> {
        let fleet = Arc::new(Self {
            config: ClientConfig {
                user_agent: "Markhor demo".to_owned(),
                cache_dir: String::new(),
                allow_loopback_http: false,
            },
            vaults: None,
            outer,
            slots: Mutex::default(),
            adding: tokio::sync::Mutex::new(()),
        });
        let names = [(PRIMARY, "Mac"), ("demo-vps", "VPS")];

        for (id, name) in names.into_iter().take(servers.max(1) as usize) {
            fleet.open_demo_slot(id, name)?;
        }

        Ok(fleet)
    }

    fn open_demo_slot(self: &Arc<Self>, id: &str, name: &str) -> Result<(), CoreError> {
        let client = MarkhorClient::demo(self.listener(id))?;
        let record = SlotRecord {
            environment_id: Some(id.to_owned()),
            name: Some(name.to_owned()),
            origin: Some(DEMO_ORIGIN.to_owned()),
        };

        self.lock_slots().push(Arc::new(Slot {
            id: id.to_owned(),
            dir: String::new(),
            client,
            record: Mutex::new(record),
            paired: AtomicBool::new(true),
        }));

        Ok(())
    }

    fn listener(self: &Arc<Self>, id: &str) -> Arc<SlotListener> {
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
        let paired = client.session.saved_pairing().is_some();
        let slot = Arc::new(Slot {
            id: id.to_owned(),
            record: Mutex::new(read_record(&dir)),
            dir,
            client,
            paired: AtomicBool::new(paired),
        });

        self.lock_slots().push(slot.clone());

        Ok(slot)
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
        let pairing = slot.client.session.saved_pairing();
        let (environment_id, name) = slot.client.session.server_identity();
        let mut held = slot.record.lock().unwrap_or_else(PoisonError::into_inner);

        slot.paired.store(pairing.is_some(), Ordering::SeqCst);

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
