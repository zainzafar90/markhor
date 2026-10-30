use log::LevelFilter;
use tauri::{AppHandle, Manager, WebviewUrl};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_log::{Target, TargetKind};

use crate::mobile::commands::{self, start_pairing};
use crate::mobile::keychain;
use crate::mobile::link::parse_pair_target;
use crate::mobile::state::MobileState;
use crate::mobile::website_data::clear_legacy_data;
use crate::mobile::window::{allow_server_page, open_main, server_url};

fn log_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_log::Builder::new()
        .targets([Target::new(TargetKind::Stderr)])
        .level(LevelFilter::Info)
        .level_for("tao", LevelFilter::Warn)
        .level_for("wry", LevelFilter::Warn)
        .build()
}

/* a link from outside must be confirmed before it re-pairs the app */
fn confirm_link(app: &AppHandle, link: &str) {
    let target = match parse_pair_target(link) {
        Ok(target) => target,
        Err(_) => {
            log::warn!("ignored a link: invalid pairing link");
            return;
        }
    };
    let app = app.clone();
    let question = format!("Pair this app with {}?", target.origin);

    app.dialog()
        .message(question)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Pair".to_owned(),
            "Cancel".to_owned(),
        ))
        .show(move |agreed| {
            if !agreed {
                return;
            }

            tauri::async_runtime::spawn(async move {
                if let Err(error) = start_pairing(&app, target).await {
                    app.dialog().message(error).show(|_| {});
                }
            });
        });
}

fn start_page(app: &AppHandle) -> Result<WebviewUrl, String> {
    let Some(pairing) = keychain::read_pairing()? else {
        return Ok(WebviewUrl::App("index.html".into()));
    };

    let url = server_url(&pairing.origin)?;

    app.state::<MobileState>().commit(
        Ok(pairing),
        |_| Ok(()),
        |grant| allow_server_page(app, grant),
    )?;
    Ok(WebviewUrl::External(url))
}

/* debug builds only: pair without typing, for simulator checks */
#[cfg(debug_assertions)]
fn pair_from_env(app: &AppHandle) {
    let Ok(link) = markhor_contract::env_names::var("MARKHOR_PAIR_LINK") else {
        return;
    };

    let app = app.clone();

    tauri::async_runtime::spawn(async move {
        let result = match parse_pair_target(&link) {
            Ok(target) => start_pairing(&app, target).await,
            Err(error) => Err(error),
        };

        match result {
            Ok(()) => log::info!("paired from MARKHOR_PAIR_LINK"),
            Err(error) => app.dialog().message(error).show(|_| {}),
        }
    });
}

#[cfg(not(debug_assertions))]
fn pair_from_env(_app: &AppHandle) {}

fn recover_start(start: Result<WebviewUrl, String>) -> (WebviewUrl, Option<String>) {
    match start {
        Ok(page) => (page, None),
        Err(error) => (WebviewUrl::App("index.html".into()), Some(error)),
    }
}

fn setup(app: &AppHandle) -> Result<(), String> {
    app.manage(MobileState::default());

    clear_legacy_data(app, finish_setup)
}

fn finish_setup(app: &AppHandle) -> Result<(), String> {
    let (start, error) = recover_start(start_page(app));

    open_main(app, start)?;

    if let Some(error) = error {
        app.dialog().message(error).show(|_| {});
    }

    pair_from_env(app);

    let links_app = app.clone();

    app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            confirm_link(&links_app, url.as_str());
        }
    });

    if let Ok(Some(urls)) = app.deep_link().get_current() {
        for url in urls {
            confirm_link(app, url.as_str());
        }
    }

    Ok(())
}

fn builder() -> tauri::Builder<tauri::Wry> {
    let builder = tauri::Builder::default();

    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_markhor_android::init());

    builder
}

pub fn run(context: tauri::Context<tauri::Wry>) -> tauri::Result<()> {
    builder()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(log_plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::mobile_pair,
            commands::mobile_page_token,
            commands::mobile_store_token,
            commands::haptic
        ])
        .setup(|app| setup(app.handle()).map_err(Into::into))
        .run(context)
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejected_legacy_server_or_locked_keychain_returns_to_pairing() {
        let insecure = super::server_url("http://legacy-mac.test").map(tauri::WebviewUrl::External);

        for failure in [insecure, Err("keychain locked".to_owned())] {
            let (page, error) = super::recover_start(failure);

            assert!(
                matches!(page, tauri::WebviewUrl::App(path) if path == std::path::Path::new("index.html"))
            );
            assert!(error.is_some());
        }
    }

    #[test]
    fn mobile_entry_compiles_on_the_host() {
        let _run: fn(tauri::Context<tauri::Wry>) -> tauri::Result<()> = super::run;
    }
}
