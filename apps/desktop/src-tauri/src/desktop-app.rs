use tauri::{Manager, RunEvent};
use tauri_plugin_window_state::StateFlags;

use crate::desktop_setup::{log_plugin, setup};
use crate::platform::speech_out::SpeechOut;
use crate::platform::speech_out_commands as reading;
use crate::shell::state::Shell;
use crate::shell::switch::on_server_menu_event;
use crate::speech::commands as dictation;
use crate::updates::commands as updater;
use crate::window::cli_shim;
use crate::window::commands;
use crate::window::editor;
use crate::window::editor_probe;
use crate::window::folder;
use crate::window::main::focus_or_open;
use crate::window::menu::build_menu;
use crate::window::menu_events::on_menu_event;
use crate::window::prefs;
use crate::window::preview;
use crate::window::quit::request_quit;
use crate::window::renderer::on_renderer_crash;
use crate::window::screen_capture;
use crate::window::shortcuts_commands as shortcuts;
use crate::window::token_commands;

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
            token_commands::shell_token_read,
            token_commands::shell_token_save,
            token_commands::shell_paired_token_read,
            token_commands::shell_paired_token_save,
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
            screen_capture::screen_capture_window,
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
