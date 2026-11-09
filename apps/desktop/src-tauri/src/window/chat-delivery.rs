use std::collections::HashSet;

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::shell::state::Shell;
use crate::window::main::{report, shows_server};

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

pub fn page_started(app: &AppHandle, label: &str) {
    app.state::<Shell>().lock().loading.start(label);
}

pub fn is_loading(app: &AppHandle, label: &str) -> bool {
    app.state::<Shell>().lock().loading.is_loading(label)
}

/* a link held during load opens once the page is up */
pub fn page_finished(app: &AppHandle, window: &WebviewWindow) {
    let origin = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.loading.finish(window.label());
        inner.server.as_ref().map(|server| server.origin.clone())
    };
    let Some(origin) = origin.filter(|origin| shows_server(window, origin)) else {
        return;
    };
    let Some(id) = app.state::<Shell>().lock().pending_chat.take() else {
        return;
    };
    let opened = window.eval(format!("window.__markhorShell?.openChat({id:?})"));

    report(window, "open held chat", opened);
}

#[cfg(test)]
mod tests {
    use super::*;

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
