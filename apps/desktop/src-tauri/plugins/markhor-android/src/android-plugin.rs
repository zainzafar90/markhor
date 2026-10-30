#![cfg(target_os = "android")]

#[path = "android-bridge.rs"]
mod bridge;

use tauri::Wry;
use tauri::plugin::{Builder, TauriPlugin};

pub use bridge::{read_secret, reset_vault, vibrate, write_secret};

const ANDROID_PACKAGE: &str = "local.markhor.android";
const ANDROID_CLASS: &str = "MarkhorAndroidPlugin";

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("markhor-android")
        .setup(|_app, api| {
            let handle = api.register_android_plugin(ANDROID_PACKAGE, ANDROID_CLASS)?;

            bridge::install(handle).map_err(Into::into)
        })
        .build()
}
