use log::LevelFilter;
use tauri::{AppHandle, Manager, WebviewUrl};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_log::{Target, TargetKind};

use crate::mobile::commands::{self, start_pairing};
use crate::mobile::keychain;
use crate::mobile::link::parse_pair_target;
use crate::mobile::state::MobileState;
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
        Err(reason) => {
            log::warn!("ignored a link: {reason}");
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

            if let Err(error) = start_pairing(&app, target) {
                log::warn!("{error}");
            }
        });
}

fn start_page(app: &AppHandle) -> Result<WebviewUrl, String> {
    let Some(origin) = keychain::read_server() else {
        return Ok(WebviewUrl::App("index.html".into()));
    };

    allow_server_page(app, &origin)?;
    app.state::<MobileState>().set_origin(&origin);
    server_url(&origin).map(WebviewUrl::External)
}

/* debug builds only: pair without typing, for simulator checks */
#[cfg(debug_assertions)]
fn pair_from_env(app: &AppHandle) {
    let Ok(link) = std::env::var("ZENRO_PAIR_LINK") else {
        return;
    };

    match parse_pair_target(&link).and_then(|target| start_pairing(app, target)) {
        Ok(()) => log::info!("paired from ZENRO_PAIR_LINK"),
        Err(error) => log::warn!("{error}"),
    }
}

#[cfg(not(debug_assertions))]
fn pair_from_env(_app: &AppHandle) {}

fn setup(app: &AppHandle) -> Result<(), String> {
    app.manage(MobileState::default());

    let start = start_page(app)?;

    open_main(app, start)?;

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

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .plugin(log_plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::mobile_pair,
            commands::mobile_page_token,
            commands::haptic
        ])
        .setup(|app| setup(app.handle()).map_err(Into::into))
        .run(tauri::generate_context!())
}
