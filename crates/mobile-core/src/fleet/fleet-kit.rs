use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{Notify, Semaphore};

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_records::ClientConfig;
use crate::ffi::ffi_traits::{CredentialVault, VaultError, VaultFactory};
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

/* a locked phone: reads fail for a moment */
#[derive(Default)]
pub struct FlakyVault {
    pub inner: MemVault,
    pub busy: AtomicBool,
}

impl CredentialVault for FlakyVault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        if self.busy.load(Ordering::SeqCst) {
            return Err(VaultError::Transient {
                reason: "locked".into(),
            });
        }

        self.inner.load()
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        self.inner.save(record)
    }

    fn clear(&self) -> Result<(), VaultError> {
        self.inner.clear()
    }
}

pub struct OneFlaky(pub Arc<FlakyVault>);

impl VaultFactory for OneFlaky {
    fn vault(&self, _slot: String) -> Arc<dyn CredentialVault> {
        self.0.clone()
    }
}

pub fn config(dir: &Path) -> ClientConfig {
    ClientConfig {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: true,
    }
}

/* answers /v1/pair; everything else is down */
pub struct PairServer {
    pub origin: String,
    pub claims: Arc<AtomicUsize>,
    pub hold: Arc<Semaphore>,
    pub arrived: Arc<Notify>,
}

impl PairServer {
    pub fn link(&self, code: &str) -> String {
        format!("{}/#pair={code}", self.origin)
    }
}

fn reply(request: &str, environment_id: &str, claims: &AtomicUsize) -> String {
    if !request.starts_with("POST /v1/pair") {
        return "HTTP/1.1 503 Down\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned();
    }

    let number = claims.fetch_add(1, Ordering::SeqCst);
    let body = format!(
        "{{\"environment_id\":\"{environment_id}\",\"device_id\":\"d\",\"token\":\"tok-{number}\"}}"
    );

    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub async fn pair_server(environment_id: &'static str, open: bool) -> PairServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let claims = Arc::new(AtomicUsize::new(0));
    let hold = Arc::new(Semaphore::new(if open { 1_000 } else { 0 }));
    let arrived = Arc::new(Notify::new());
    let (counted, gate, told) = (claims.clone(), hold.clone(), arrived.clone());

    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let (counted, gate, told) = (counted.clone(), gate.clone(), told.clone());

            tokio::spawn(async move {
                let mut bytes = vec![0; 4_096];
                let read = stream.read(&mut bytes).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&bytes[..read]).into_owned();

                if request.starts_with("POST /v1/pair") {
                    told.notify_one();

                    let _pass = gate.acquire().await;
                }

                let answer = reply(&request, environment_id, &counted);

                _ = stream.write_all(answer.as_bytes()).await;
            });
        }
    });

    PairServer {
        origin,
        claims,
        hold,
        arrived,
    }
}

/* the stream and calls stay down */
pub fn offline_origin() -> &'static str {
    "http://127.0.0.1:9"
}

pub fn open(dir: &Path, vaults: &Arc<Vaults>) -> Arc<MarkhorFleet> {
    MarkhorFleet::new(config(dir), vaults.clone(), Arc::new(Quiet)).unwrap()
}

pub const ENV_A: &str = "01920000-0000-7000-8000-00000000000a";
pub const ENV_B: &str = "01920000-0000-7000-8000-00000000000b";

pub fn dir_text(dir: &tempfile::TempDir) -> &str {
    dir.path().to_str().unwrap()
}
