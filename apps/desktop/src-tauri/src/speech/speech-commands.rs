use std::sync::Arc;
use std::time::Duration;

use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Manager, State, Webview};
use tokio::sync::oneshot;

use crate::server::origin::origin_of;
use crate::shell::state::Shell;
use crate::speech::bridge::{
    drop_take, force_end, on_main, open_take, sink_for, stop_take, unavailable,
};
use crate::speech::event::{Event, Failure, Reason};
use crate::speech::languages::on_device_languages;
use crate::speech::locale::valid_tag;
use crate::speech::permission::ensure;
use crate::speech::session::{Lease, Speech};

/* the page also caps a take; this is the backstop */
const BACKSTOP: Duration = Duration::from_secs(125);

/* after the stop, a take that never finalizes is cut off */
const GRACE: Duration = Duration::from_secs(5);

/* only the chosen server's own page may listen */
pub fn from_server_page(webview: &Webview, shell: &Shell) -> bool {
    let page = webview
        .url()
        .ok()
        .and_then(|url| origin_of(url.as_str()).ok());

    shell.server_origin().is_some() && shell.server_origin() == page
}

/* ends a take that outlived the page's own limit */
fn spawn_backstop(app: AppHandle, label: String, lease: Lease) -> JoinHandle<()> {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(BACKSTOP).await;

        if !app.state::<Speech>().is_current(lease.id) {
            return;
        }

        let main = app.clone();
        let ender = app.clone();
        let owner = label.clone();
        let stopping = on_main(&main, move || {
            /* no open mic yet: end the lease so a late grant opens nothing */
            if !stop_take(lease.id) {
                force_end(&ender, &owner, lease);
            }
        });

        if let Err(failure) = stopping {
            log::warn!("backstop could not stop dictation: {}", failure.message);
        }

        tokio::time::sleep(GRACE).await;
        force_end(&app, &label, lease);
    })
}

/* results arrive as page events; the call itself only validates and starts */
#[tauri::command]
pub fn dictation_start(
    app: AppHandle,
    webview: Webview,
    speech: State<'_, Speech>,
    shell: State<'_, Shell>,
    language: Option<String>,
) -> Result<u64, Failure> {
    if !from_server_page(&webview, &shell) {
        return Err(unavailable("Dictation is only for Markhor's own page"));
    }

    if language.as_deref().is_some_and(|tag| !valid_tag(tag)) {
        return Err(Failure::new(
            Reason::UnsupportedLanguage,
            "That is not a language tag",
        ));
    }

    let lease = speech.begin(webview.label())?;
    let id = lease.id;
    let sink = sink_for(&app, webview.label().to_owned(), lease);
    let opener = app.clone();
    let main = app.clone();
    let report = Arc::clone(&sink);

    ensure(move |granted| match granted {
        Err(failure) => report(Event::Failed(failure)),
        Ok(()) => {
            let failed = Arc::clone(&report);

            if let Err(failure) = on_main(&main, move || open_take(&opener, id, language, sink)) {
                failed(Event::Failed(failure));
            }
        }
    });
    speech.hold_backstop(id, spawn_backstop(app, webview.label().to_owned(), lease));
    Ok(id)
}

#[tauri::command]
pub fn dictation_stop(
    app: AppHandle,
    webview: Webview,
    speech: State<'_, Speech>,
) -> Result<(), Failure> {
    match speech.current_for(webview.label()) {
        Some(id) => on_main(&app, move || {
            stop_take(id);
        }),
        None => Ok(()),
    }
}

/* nothing more reaches the page after this */
#[tauri::command]
pub fn dictation_cancel(
    app: AppHandle,
    webview: Webview,
    speech: State<'_, Speech>,
) -> Result<(), Failure> {
    match speech.current_for(webview.label()) {
        Some(id) => {
            speech.finish(id);
            on_main(&app, move || drop_take(id))
        }
        None => Ok(()),
    }
}

#[tauri::command]
pub async fn dictation_languages(app: AppHandle) -> Result<Vec<String>, Failure> {
    let (send, receive) = oneshot::channel();

    on_main(&app, move || {
        if send.send(on_device_languages()).is_err() {
            log::warn!("nobody was waiting for the dictation languages");
        }
    })?;
    receive
        .await
        .map_err(|_| unavailable("Dictation could not list languages"))?
}

#[tauri::command]
pub fn dictation_open_settings() -> Result<(), Failure> {
    std::process::Command::new("/usr/bin/open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy")
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            log::warn!("cannot open System Settings: {error}");
            unavailable("Could not open System Settings")
        })
}
