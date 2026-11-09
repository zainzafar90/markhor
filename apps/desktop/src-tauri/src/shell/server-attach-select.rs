use tauri::{AppHandle, Manager};

use crate::platform::keychain;
use crate::server::choice::Candidate;
use crate::shell::connect::set_phase;
use crate::shell::state::{Phase, Shell};
use crate::tracker::run::TrackerInput;
use crate::tray::state::Link;
use crate::window::menu::refresh_app_menu;

pub struct Before {
    server: Option<Candidate>,
    tray_server: Option<String>,
    phase: Phase,
    link: Link,
    tracker: TrackerInput,
    pub chat: Option<String>,
}

pub fn restore(app: &AppHandle, before: Before) {
    let shell = app.state::<Shell>();

    {
        let mut inner = shell.lock();

        inner.server = before.server;
        inner.tray.server = before.tray_server;
        inner.pending_chat = before.chat;
    }
    shell.tracker.set(|input| {
        *input = before.tracker;
        true
    });
    set_phase(app, before.phase, before.link);
    refresh_app_menu(app);
}

pub fn select(shell: &Shell, candidate: &Candidate, origin: &str) -> Before {
    let mut tracker = TrackerInput::default();

    shell.tracker.set(|input| {
        tracker = input.clone();
        false
    });

    let (before, keychain_on) = {
        let mut inner = shell.lock();
        let before = Before {
            server: inner.server.replace(candidate.clone()),
            tray_server: inner.tray.server.replace(candidate.name.clone()),
            phase: inner.phase.clone(),
            link: inner.tray.link,
            tracker,
            chat: inner.pending_chat.take(),
        };

        (before, inner.keychain_tokens)
    };
    let saved_token = keychain_on.then(|| keychain::read(origin)).flatten();

    shell.tracker.set(|input| {
        let same = input.origin.as_deref() == Some(origin);

        input.origin = Some(origin.to_owned());
        input.token = if same {
            input.token.take().or(saved_token)
        } else {
            saved_token
        };
        input.token_missing = false;
        true
    });
    before
}
