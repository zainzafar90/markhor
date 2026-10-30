use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use super::*;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_traits::ClientListener;
use crate::session::session_core::Options;
use crate::wire::wire_http::build_client;

struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

struct Saves(Mutex<u32>);

impl CredentialVault for Saves {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        *self.0.lock().unwrap() += 1;

        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

fn pairing_of(origin: &str) -> Pairing {
    Pairing::new(origin.to_owned(), Some("t".into()))
}

/* delivery reads the transport and the origin; they must never disagree */
#[test]
fn the_transport_and_the_origin_change_in_one_step() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: String::new(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), runtime.handle().clone()).unwrap();
    let session = Session::new(
        runtime.handle().clone(),
        notifier,
        Arc::new(Saves(Mutex::new(0))),
        options,
    )
    .unwrap();
    let client = build_client("test").unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let torn = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (session, stop, torn) = (session.clone(), stop.clone(), torn.clone());

        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let state = session.lock();
                let seen = state.transport.as_deref().zip(state.pairing.as_ref());

                if let Some((Transport::Http(http), pairing)) = seen
                    && http.origin != pairing.origin
                {
                    torn.store(true, Ordering::Relaxed);
                }
            }
        })
    };

    for round in 0..3_000 {
        let origin = format!("https://phone{}.test", round % 2);
        let http = HttpTransport::new(client.clone(), origin.clone(), "t".into());

        session.adopt(&pairing_of(&origin), http).unwrap();
    }

    stop.store(true, Ordering::Relaxed);
    watcher.join().unwrap();

    assert!(!torn.load(Ordering::Relaxed));
}
