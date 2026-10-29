#![cfg(target_os = "android")]

#[path = "android-bridge.rs"]
mod bridge;

use tauri::Wry;
use tauri::plugin::{Builder, TauriPlugin};

pub use bridge::{read_secret, vibrate, write_secret};

const ANDROID_PACKAGE: &str = "local.zenro.android";
const ANDROID_CLASS: &str = "ZenroAndroidPlugin";

/* Rust-only plugin: no command is reachable from a page */
pub fn init() -> TauriPlugin<Wry> {
    Builder::new("zenro-android")
        .setup(|_app, api| {
            let handle = api.register_android_plugin(ANDROID_PACKAGE, ANDROID_CLASS)?;

            bridge::install(handle).map_err(Into::into)
        })
        .build()
}
