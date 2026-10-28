#[cfg(desktop)]
#[path = "desktop-app.rs"]
mod desktop_app;

#[cfg(any(mobile, test))]
mod mobile {
    #[cfg(mobile)]
    #[path = "mobile-app.rs"]
    pub mod app;
    #[cfg(mobile)]
    #[path = "mobile-commands.rs"]
    pub mod commands;
    #[path = "haptic-feedback.rs"]
    pub mod haptic;
    #[cfg(mobile)]
    #[path = "pair-keychain.rs"]
    pub mod keychain;
    #[path = "pair-link.rs"]
    pub mod link;
    #[path = "token-seed.rs"]
    pub mod seed;
    #[cfg(mobile)]
    #[path = "mobile-state.rs"]
    pub mod state;
    #[cfg(mobile)]
    #[path = "mobile-window.rs"]
    pub mod window;
}

#[cfg(mobile)]
mod server {
    #[path = "server-origin.rs"]
    pub mod origin;
}

#[cfg(desktop)]
mod platform {
    #[path = "keychain-token.rs"]
    pub mod keychain;
    #[path = "notify-waiting.rs"]
    pub mod notify;
    #[path = "global-shortcut.rs"]
    pub mod shortcut;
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
    #[path = "connect-flow.rs"]
    pub mod connect;
    #[path = "deep-link.rs"]
    pub mod deep_link;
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
}

#[cfg(desktop)]
mod tray {
    #[path = "tray-menu.rs"]
    pub mod menu;
    #[path = "tray-state.rs"]
    pub mod state;
}

#[cfg(desktop)]
mod window {
    #[path = "window-actions.rs"]
    pub mod actions;
    #[path = "page-commands.rs"]
    pub mod commands;
    #[path = "external-links.rs"]
    pub mod external;
    #[path = "main-window.rs"]
    pub mod main;
    #[path = "app-menu.rs"]
    pub mod menu;
    #[path = "server-nav.rs"]
    pub mod nav;
    #[path = "preview-window.rs"]
    pub mod preview;
    #[path = "probe-actions.rs"]
    pub mod probe;
    #[path = "quit-guard.rs"]
    pub mod quit;
    #[path = "renderer-crash.rs"]
    pub mod renderer;
    #[path = "server-menu.rs"]
    pub mod server_menu;
}

/* the one entry for desktop, iOS and Android */
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(desktop)]
    let result = desktop_app::run();
    #[cfg(mobile)]
    let result = mobile::app::run();

    if let Err(error) = result {
        eprintln!("zenro: {error}");
        std::process::exit(1);
    }
}
