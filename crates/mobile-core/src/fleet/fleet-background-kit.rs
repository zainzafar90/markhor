use std::sync::Arc;

use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::fleet::fleet_kit::{Vaults, offline_origin, open};
use crate::fleet::fleet_slot::PRIMARY;

pub const SLOT: &str = "01920000-0000-7000-8000-000000000001";

pub async fn silent_origin() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());

    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut bytes = vec![0; 1_024];

                while stream.read(&mut bytes).await.is_ok_and(|read| read > 0) {}
            });
        }
    });

    origin
}

pub fn two_slots(dir: &tempfile::TempDir, vaults: &Arc<Vaults>, second: &str) -> Arc<MarkhorFleet> {
    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    vaults.paired(PRIMARY, offline_origin());
    vaults.paired(SLOT, second);

    open(dir.path(), vaults)
}
