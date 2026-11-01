use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex};

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ClientConfig;
use crate::ffi::ffi_traits::ClientListener;
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord};
use crate::session::session_core::DEMO_ORIGIN;

impl Fleet {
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
            removals: AtomicU64::new(0),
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
            retired: AtomicBool::new(false),
        }));

        Ok(())
    }
}
