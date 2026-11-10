use std::time::Duration;

use log::LevelFilter;
use tauri::{AppHandle, Manager};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_log::{Target, TargetKind};

use crate::platform::notify::setup_notices;
use crate::platform::shortcut::register_shortcut;
use crate::platform::speech_out::SpeechOut;
use crate::platform::wake::on_wake;
use crate::shell::connect::connect;
use crate::shell::deep_link::{DeepLink, parse};
use crate::shell::deep_link_pair::confirm_pair;
use crate::shell::settings::{self, settings_path};
use crate::shell::state::Shell;
use crate::shell::tracker_link::tracker_publish;
use crate::speech::session::Speech;
use crate::tracker::run::Tracker;
use crate::tray::menu::build_tray;
use crate::updates::commands::{self as updater, UpdaterHandle};
use crate::window::actions::{open_chat, wake_pages};
use crate::window::main::PROBE_ENV;
use crate::window::menu::refresh_app_menu;
use crate::window::new_chat_link::open_new_chat;
use crate::window::probe::{epoch_ms, run_probe_actions};

pub fn log_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_log::Builder::new()
        .targets([
            Target::new(TargetKind::Stderr),
            Target::new(TargetKind::LogDir {
                file_name: Some("desktop".to_owned()),
            }),
        ])
        .level(LevelFilter::Info)
        .level_for("tao", LevelFilter::Warn)
        .level_for("wry", LevelFilter::Warn)
        .build()
}

/* unknown links do nothing but say so */
pub fn open_link(app: &AppHandle, link: &str) {
    match parse(link) {
        Ok(DeepLink::Chat(id)) => open_chat(app, id),
        Ok(DeepLink::NewChat(prompt)) => open_new_chat(app, prompt),
        Ok(DeepLink::Pair(pair)) => confirm_pair(app, pair),
        Err(reason) => {
            log::warn!("ignored a link: {reason}");
            app.dialog()
                .message(format!("Markhor ignored a link: {reason}."))
                .kind(MessageDialogKind::Info)
                .show(|_| {});
        }
    }
}

async fn launch_updates(app: AppHandle) {
    let handle = app.state::<UpdaterHandle>();
    let shell = app.state::<Shell>();

    updater::launch_check(app.clone(), &handle, &shell).await;
}

pub fn setup(app: &AppHandle) -> Result<(), String> {
    if markhor_contract::env_names::var_os(PROBE_ENV).is_some() {
        println!("setup_epoch_ms={}", epoch_ms());
    }

    settings::home()?;

    let config_dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("no config folder: {error}"))?;

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(3))
        /* a pooled socket may be dead after sleep */
        .pool_max_idle_per_host(0)
        .build()
        .map_err(|error| format!("cannot build the HTTP client: {error}"))?;

    let tracker = Tracker::start(client.clone(), tracker_publish(app.clone()));
    let path = settings_path(&config_dir);

    app.manage(Shell::new(path.clone(), client, tracker));
    app.manage(Speech::default());
    app.manage(UpdaterHandle::default());
    app.manage(SpeechOut::default());
    build_tray(app).map_err(|error| format!("cannot add the menu bar item: {error}"))?;
    setup_notices(app);
    refresh_app_menu(app);

    let wake_app = app.clone();

    on_wake(move || {
        log::info!("system woke; reconnecting now");
        wake_app.state::<Shell>().tracker.wake();
        wake_pages(&wake_app);
    });

    let links_app = app.clone();

    app.deep_link().on_open_url(move |event| {
        for url in event.urls() {
            open_link(&links_app, url.as_str());
        }
    });

    match settings::load(&path) {
        Ok(loaded) => register_shortcut(app, loaded.global_shortcut.as_deref()),
        Err(error) => log::warn!("no global shortcut: {error}"),
    }

    tauri::async_runtime::spawn(connect(app.clone()));
    tauri::async_runtime::spawn(launch_updates(app.clone()));
    run_probe_actions(app);

    Ok(())
}
