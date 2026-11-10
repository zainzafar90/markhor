#[cfg(desktop)]
#[path = "desktop-app.rs"]
mod desktop_app;

#[cfg(any(mobile, test))]
#[path = "mobile/mobile-module.rs"]
mod mobile;

#[cfg(mobile)]
mod server {
    #[path = "server-origin.rs"]
    pub mod origin;
}

#[cfg(desktop)]
mod platform {
    #[path = "dock-badge.rs"]
    pub mod dock_badge;
    #[path = "keychain-token.rs"]
    pub mod keychain;
    #[path = "notify-waiting.rs"]
    pub mod notify;
    #[path = "global-shortcut.rs"]
    pub mod shortcut;
    #[path = "shortcuts-file.rs"]
    pub mod shortcuts_file;
    #[path = "speech-out.rs"]
    pub mod speech_out;
    #[path = "speech-out-commands.rs"]
    pub mod speech_out_commands;
    #[path = "speech-out-voice.rs"]
    pub mod speech_voice;
    #[path = "wake-observer.rs"]
    pub mod wake;
}

#[cfg(desktop)]
mod sync {
    #[path = "poison-lock.rs"]
    pub mod poison_lock;
}

#[cfg(desktop)]
mod server {
    #[path = "server-choice.rs"]
    pub mod choice;
    #[path = "launchd-bind.rs"]
    pub mod launchd;
    #[path = "server-list.rs"]
    pub mod list;
    #[path = "server-origin.rs"]
    pub mod origin;
    #[path = "server-probe.rs"]
    pub mod probe;
    #[path = "server-spawn.rs"]
    pub mod spawn;
    #[path = "server-command-timeout.rs"]
    pub mod timed;
}

#[cfg(desktop)]
mod shell {
    #[path = "server-attach.rs"]
    pub mod attach;
    #[path = "server-attach-select.rs"]
    pub mod attach_select;
    #[path = "connect-flow.rs"]
    pub mod connect;
    #[path = "deep-link.rs"]
    pub mod deep_link;
    #[path = "deep-link-pair.rs"]
    pub mod deep_link_pair;
    #[path = "bundle-entitlements.rs"]
    pub mod entitlements;
    #[path = "switch-fence.rs"]
    pub mod fence;
    #[path = "last-server.rs"]
    pub mod last_server;
    #[path = "own-server.rs"]
    pub mod own;
    #[path = "desktop-settings.rs"]
    pub mod settings;
    #[path = "settings-update.rs"]
    pub mod settings_update;
    #[path = "shell-state.rs"]
    pub mod state;
    #[path = "server-switch.rs"]
    pub mod switch;
    #[path = "tracker-link.rs"]
    pub mod tracker_link;
}

#[cfg(desktop)]
mod speech {
    #[path = "speech-bridge.rs"]
    pub mod bridge;
    #[path = "speech-capture.rs"]
    pub mod capture;
    #[path = "speech-commands.rs"]
    pub mod commands;
    #[path = "speech-event.rs"]
    pub mod event;
    #[path = "speech-languages.rs"]
    pub mod languages;
    #[path = "speech-level.rs"]
    pub mod level;
    #[path = "speech-lifecycle.rs"]
    pub mod lifecycle;
    #[path = "speech-locale.rs"]
    pub mod locale;
    #[path = "speech-objc.rs"]
    pub mod objc;
    #[path = "speech-permission.rs"]
    pub mod permission;
    #[path = "speech-recognition.rs"]
    pub mod recognition;
    #[path = "speech-session.rs"]
    pub mod session;
    #[path = "speech-take.rs"]
    pub mod take;
}

#[cfg(desktop)]
mod tracker {
    #[path = "conversation-counts.rs"]
    pub mod counts;
    #[path = "event-follow.rs"]
    pub mod follow;
    #[path = "run-tracker.rs"]
    pub mod run;
    #[path = "sse-lines.rs"]
    pub mod sse;
    #[path = "update-check.rs"]
    pub mod update;
}

#[cfg(desktop)]
mod tray {
    #[path = "tray-menu.rs"]
    pub mod menu;
    #[path = "tray-state.rs"]
    pub mod state;
}

#[cfg(desktop)]
mod updates {
    #[path = "updater-commands.rs"]
    pub mod commands;
    #[path = "updater-config.rs"]
    pub mod config;
    #[path = "updater-menu.rs"]
    pub mod menu;
    #[path = "updater-state.rs"]
    pub mod state;
}

#[cfg(desktop)]
mod window {
    #[path = "window-actions.rs"]
    pub mod actions;
    #[path = "chat-delivery.rs"]
    pub mod chat_delivery;
    #[path = "cli-shim-commands.rs"]
    pub mod cli_shim;
    #[path = "cli-shim-plan.rs"]
    pub mod cli_shim_plan;
    #[path = "page-commands.rs"]
    pub mod commands;
    #[path = "editor-bridge.rs"]
    pub mod editor;
    #[path = "editor-probe.rs"]
    pub mod editor_probe;
    #[path = "external-links.rs"]
    pub mod external;
    #[path = "folder-reveal.rs"]
    pub mod folder;
    #[path = "main-window.rs"]
    pub mod main;
    #[path = "app-menu.rs"]
    pub mod menu;
    #[path = "app-menu-events.rs"]
    pub mod menu_events;
    #[path = "server-nav.rs"]
    pub mod nav;
    #[path = "new-chat-link.rs"]
    pub mod new_chat_link;
    #[path = "desktop-prefs.rs"]
    pub mod prefs;
    #[path = "preview-window.rs"]
    pub mod preview;
    #[path = "probe-actions.rs"]
    pub mod probe;
    #[path = "quit-guard.rs"]
    pub mod quit;
    #[path = "quit-twice.rs"]
    pub mod quit_twice;
    #[path = "renderer-crash.rs"]
    pub mod renderer;
    #[path = "server-menu.rs"]
    pub mod server_menu;
    #[path = "shortcuts-commands.rs"]
    pub mod shortcuts_commands;
}

/* the one entry for desktop, iOS and Android */
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(desktop)]
    let result = desktop_app::run();
    #[cfg(mobile)]
    let result = mobile::app::run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("markhor: {error}");
        std::process::exit(1);
    }
}
