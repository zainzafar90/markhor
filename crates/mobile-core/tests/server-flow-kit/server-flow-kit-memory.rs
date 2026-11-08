use std::sync::Mutex;

use markhor_mobile::{ChangeScope, ClientListener, CredentialVault, VaultError};

#[derive(Default)]
pub struct MemoryVault(pub Mutex<Option<String>>);

impl CredentialVault for MemoryVault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(record);
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

#[derive(Default)]
pub struct Calls(pub Mutex<u32>);

impl ClientListener for Calls {
    fn on_change(&self, _scope: ChangeScope) {
        *self.0.lock().unwrap() += 1;
    }
}
