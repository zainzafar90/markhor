use std::sync::OnceLock;
use std::thread;

use serde::{Deserialize, Serialize};
use tauri::Wry;
use tauri::plugin::PluginHandle;

static HANDLE: OnceLock<PluginHandle<Wry>> = OnceLock::new();

#[derive(Serialize)]
struct SecretRef<'a> {
    account: &'a str,
    value: Option<&'a str>,
}

#[derive(Deserialize)]
struct SecretValue {
    value: Option<String>,
}

#[derive(Serialize)]
struct Vibration<'a> {
    kind: &'a str,
}

pub fn install(handle: PluginHandle<Wry>) -> Result<(), String> {
    HANDLE
        .set(handle)
        .map_err(|_| "The Android bridge is already installed.".to_owned())
}

fn handle() -> Result<&'static PluginHandle<Wry>, String> {
    HANDLE
        .get()
        .ok_or_else(|| "The Android bridge is not ready.".to_owned())
}

/* off-thread avoids main thread deadlock */
fn off_thread<T: Send>(call: impl FnOnce() -> Result<T, String> + Send) -> Result<T, String> {
    thread::scope(|scope| {
        scope
            .spawn(call)
            .join()
            .map_err(|_| "The Android bridge call crashed.".to_owned())?
    })
}

pub fn read_secret(account: &str) -> Result<Option<String>, String> {
    let handle = handle()?;

    off_thread(|| {
        handle
            .run_mobile_plugin::<SecretValue>(
                "secretRead",
                SecretRef {
                    account,
                    value: None,
                },
            )
            .map(|saved| saved.value)
            .map_err(|error| format!("keystore read failed: {error}"))
    })
}

pub fn write_secret(account: &str, value: &str) -> Result<(), String> {
    let handle = handle()?;

    off_thread(|| {
        handle
            .run_mobile_plugin::<serde_json::Value>(
                "secretWrite",
                SecretRef {
                    account,
                    value: Some(value),
                },
            )
            .map(|_| ())
            .map_err(|error| format!("keystore write failed: {error}"))
    })
}

pub fn reset_vault() -> Result<(), String> {
    let handle = handle()?;

    off_thread(|| {
        handle
            .run_mobile_plugin::<serde_json::Value>("secretReset", serde_json::json!({}))
            .map(|_| ())
            .map_err(|error| format!("keystore reset failed: {error}"))
    })
}

pub fn vibrate(kind: &'static str) {
    let Ok(handle) = handle() else {
        log::warn!("haptic skipped: Android bridge not ready");
        return;
    };

    thread::spawn(move || {
        let result = handle.run_mobile_plugin::<serde_json::Value>("vibrate", Vibration { kind });

        if result.is_err() {
            log::warn!("haptic failed");
        }
    });
}
