use std::time::Duration;

use log::LevelFilter;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_window_state::StateFlags;

use crate::platform::notify::setup_notices;
use crate::platform::shortcut::register_shortcut;
use crate::platform::speech_out::SpeechOut;
use crate::platform::speech_out_commands as reading;
use crate::platform::wake::on_wake;
use crate::shell::connect::connect;
use crate::shell::deep_link::{DeepLink, parse};
use crate::shell::deep_link_pair::confirm_pair;
use crate::shell::settings::{self, settings_path};
use crate::shell::state::Shell;
use crate::shell::switch::on_server_menu_event;
use crate::shell::tracker_link::tracker_publish;
use crate::speech::commands as dictation;
use crate::speech::session::Speech;
use crate::tracker::run::Tracker;
use crate::tray::menu::build_tray;
use crate::updates::commands::{self as updater, UpdaterHandle};
use crate::window::actions::{open_chat, wake_pages};
use crate::window::cli_shim;
use crate::window::commands;
use crate::window::editor;
use crate::window::editor_probe;
use crate::window::folder;
use crate::window::main::PROBE_ENV;
use crate::window::main::focus_or_open;
use crate::window::menu::{build_menu, refresh_app_menu};
use crate::window::menu_events::on_menu_event;
use crate::window::new_chat_link::open_new_chat;
use crate::window::prefs;
use crate::window::preview;
use crate::window::probe::{epoch_ms, run_probe_actions};
use crate::window::quit::request_quit;
use crate::window::renderer::on_renderer_crash;
use crate::window::shortcuts_commands as shortcuts;

fn log_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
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

fn setup(app: &AppHandle) -> Result<(), String> {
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

pub fn run() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Err(error) = focus_or_open(app) {
                log::warn!("{error}");
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(log_plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::all() - StateFlags::VISIBLE)
                .build(),
        )
        .on_web_content_process_terminate(on_renderer_crash)
        .menu(build_menu)
        .on_menu_event(|app, event| {
            on_server_menu_event(app, event.id().as_ref());
            on_menu_event(app, event);
        })
        .invoke_handler(tauri::generate_handler![
            commands::shell_page_token,
            commands::shell_first_rows,
            commands::shell_global_shortcut,
            commands::local_state,
            commands::local_retry,
            commands::local_start,
            commands::local_connect,
            dictation::dictation_start,
            dictation::dictation_stop,
            dictation::dictation_cancel,
            dictation::dictation_languages,
            dictation::dictation_open_settings,
            reading::speech_speak,
            reading::speech_pause,
            reading::speech_resume,
            reading::speech_stop,
            preview::preview_pop_out,
            folder::folder_reveal,
            editor::editor_open,
            editor_probe::editors_installed,
            shortcuts::shell_shortcuts_read,
            shortcuts::shell_shortcuts_write,
            shortcuts::shell_shortcuts_hydrate,
            prefs::desktop_prefs_read,
            prefs::desktop_prefs_write,
            cli_shim::cli_shim_state,
            cli_shim::cli_shim_install,
            cli_shim::cli_shim_remove,
            updater::updater_state,
            updater::updater_check,
            updater::updater_install,
            updater::updater_restart
        ])
        .setup(|app| setup(app.handle()).map_err(Into::into))
        .build(tauri::generate_context!())?;

    app.run(|app, event| match event {
        /* last window closed: the menu bar item stays */
        RunEvent::ExitRequested {
            api, code: None, ..
        } => api.prevent_exit(),
        /* Dock or system quit gets the same guard */
        RunEvent::ExitRequested { api, .. } if !app.state::<Shell>().lock().quitting => {
            api.prevent_exit();
            request_quit(app);
        }
        /* a paused voice would outlive the app */
        RunEvent::Exit => app.state::<SpeechOut>().stop(),
        RunEvent::Reopen { .. } => {
            if let Err(error) = focus_or_open(app) {
                log::warn!("{error}");
            }
        }
        _ => {}
    });

    Ok(())
}
