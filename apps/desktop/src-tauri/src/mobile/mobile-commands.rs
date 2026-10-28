use tauri::{AppHandle, Manager, State, Webview};

use crate::mobile::haptic::{Haptic, fire};
use crate::mobile::keychain;
use crate::mobile::link::{PairTarget, parse_pair_target};
use crate::mobile::state::MobileState;
use crate::mobile::window::{allow_server_page, navigate, open_main};
use crate::server::origin::origin_of;

/* a new pairing never reuses an older token */
pub fn start_pairing(app: &AppHandle, target: PairTarget) -> Result<(), String> {
    keychain::forget_token(&target.origin);
    keychain::save_server(&target.origin)?;
    allow_server_page(app, &target.origin)?;
    app.state::<MobileState>().set_origin(&target.origin);

    match app.get_webview_window(crate::mobile::window::MAIN) {
        Some(_) => navigate(app, target.url),
        None => open_main(app, tauri::WebviewUrl::External(target.url)).map(|_| ()),
    }
}

/* the bundled pair page; never a server page */
#[tauri::command]
pub fn mobile_pair(app: AppHandle, link: String) -> Result<(), String> {
    start_pairing(&app, parse_pair_target(&link)?)
}

/* tokens only from the paired server's own page */
#[tauri::command]
pub fn mobile_page_token(webview: Webview, state: State<'_, MobileState>, token: Option<String>) {
    let page = webview
        .url()
        .ok()
        .and_then(|url| origin_of(url.as_str()).ok());
    let Some(origin) = state
        .origin()
        .filter(|origin| page.as_ref() == Some(origin))
    else {
        log::warn!("ignored a token report from an unpaired page");
        return;
    };
    let token = token
        .map(|token| token.trim().to_owned())
        .filter(|token| !token.is_empty());

    let Some(token) = token else {
        keychain::forget_token(&origin);
        return;
    };

    if keychain::read_token(&origin).as_deref() == Some(token.as_str()) {
        return;
    }

    if let Err(error) = keychain::save_token(&origin, &token) {
        log::warn!("{error}");
    }
}

#[tauri::command]
pub fn haptic(app: AppHandle, kind: Haptic) {
    if let Err(error) = app.run_on_main_thread(move || fire(kind)) {
        log::warn!("haptic skipped: {error}");
    }
}
