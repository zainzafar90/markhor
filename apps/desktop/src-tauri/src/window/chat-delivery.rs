use std::collections::HashSet;

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::shell::state::{Inner, Shell};
use crate::window::main::{report, shows_server, windows};

/* labels of windows between load start and finish */
#[derive(Default)]
pub struct Loading(HashSet<String>);

impl Loading {
    pub fn start(&mut self, label: &str) {
        self.0.insert(label.to_owned());
    }

    pub fn finish(&mut self, label: &str) {
        self.0.remove(label);
    }

    pub fn is_loading(&self, label: &str) -> bool {
        self.0.contains(label)
    }
}

/* the newest link wins: the older one is dropped */
pub fn hold_chat(inner: &mut Inner, id: String) {
    hold_latest(&mut inner.pending_chat, &mut inner.pending_prompt, id);
}

pub fn hold_prompt(inner: &mut Inner, prompt: String) {
    hold_latest(&mut inner.pending_prompt, &mut inner.pending_chat, prompt);
}

fn hold_latest(slot: &mut Option<String>, other: &mut Option<String>, value: String) {
    *other = None;
    *slot = Some(value);
}

pub fn page_started(app: &AppHandle, label: &str) {
    app.state::<Shell>().lock().loading.start(label);
}

pub fn is_loading(app: &AppHandle, label: &str) -> bool {
    app.state::<Shell>().lock().loading.is_loading(label)
}

pub fn server_window(app: &AppHandle) -> Option<WebviewWindow> {
    let origin = app.state::<Shell>().server_origin()?;

    windows(app)
        .into_iter()
        .find(|window| shows_server(window, &origin))
}

/* the page fills the composer; nothing is sent */
pub fn send_prompt(window: &WebviewWindow, prompt: &str) {
    match serde_json::to_string(prompt) {
        Ok(text) => {
            let sent = window.eval(format!("window.__markhorShell?.newChat({text})"));

            report(window, "prefill a new chat", sent);
        }
        Err(error) => log::warn!("cannot encode the prompt: {error}"),
    }
}

/* a link held during load opens after */
pub fn page_finished(app: &AppHandle, window: &WebviewWindow) {
    let origin = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.loading.finish(window.label());
        inner.server.as_ref().map(|server| server.origin.clone())
    };
    if !origin.is_some_and(|origin| shows_server(window, &origin)) {
        return;
    }
    let (chat, prompt) = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        (inner.pending_chat.take(), inner.pending_prompt.take())
    };

    if let Some(id) = chat {
        let opened = window.eval(format!("window.__markhorShell?.openChat({id:?})"));

        report(window, "open held chat", opened);
    }
    if let Some(prompt) = prompt {
        send_prompt(window, &prompt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_held_link_replaces_the_other_kind() {
        let (mut chat, mut prompt) = (None, None);

        hold_latest(&mut prompt, &mut chat, "fix it".to_owned());
        hold_latest(&mut chat, &mut prompt, "chat-1".to_owned());
        assert_eq!((chat.as_deref(), prompt.as_deref()), (Some("chat-1"), None));

        hold_latest(&mut prompt, &mut chat, "later".to_owned());
        assert_eq!((chat.as_deref(), prompt.as_deref()), (None, Some("later")));
    }

    #[test]
    fn a_window_is_loading_until_it_finishes() {
        let mut loading = Loading::default();

        assert!(!loading.is_loading("main-1"));
        loading.start("main-1");
        assert!(loading.is_loading("main-1"));
        assert!(!loading.is_loading("main-2"));
        loading.finish("main-1");
        assert!(!loading.is_loading("main-1"));
    }
}
