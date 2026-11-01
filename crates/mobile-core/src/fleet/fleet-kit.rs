use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_records::ClientConfig;
use crate::ffi::ffi_traits::{CredentialVault, VaultFactory};
use crate::pair::pair_record::Pairing;
use crate::session::session_check_kit::{MemVault, save_pairing};
use crate::session::session_dispatch_kit::Quiet;

#[derive(Default)]
pub struct Vaults(pub Mutex<HashMap<String, Arc<MemVault>>>);

impl Vaults {
    pub fn slot(&self, slot: &str) -> Arc<MemVault> {
        self.0
            .lock()
            .unwrap()
            .entry(slot.to_owned())
            .or_default()
            .clone()
    }

    pub fn paired(self: &Arc<Self>, slot: &str, origin: &str) -> Pairing {
        let pairing = Pairing::new(origin.to_owned(), Some("token".to_owned()));

        save_pairing(&self.slot(slot), &pairing);

        pairing
    }
}

impl VaultFactory for Vaults {
    fn vault(&self, slot: String) -> Arc<dyn CredentialVault> {
        self.slot(&slot)
    }
}

pub fn config(dir: &Path) -> ClientConfig {
    ClientConfig {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: true,
    }
}

pub fn open(dir: &Path, vaults: &Arc<Vaults>) -> Arc<MarkhorFleet> {
    MarkhorFleet::new(config(dir), vaults.clone(), Arc::new(Quiet)).unwrap()
}
