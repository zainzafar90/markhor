use tauri::ipc::CommandScope;
use tauri::{AppHandle, Manager, State, Webview};

use crate::mobile::haptic::{Haptic, fire};
use crate::mobile::link::{PairTarget, parse_pair_target};
use crate::mobile::policy::is_local;
use crate::mobile::state::{Grant, MobileState};
use crate::mobile::vault::guarded;
use crate::mobile::window::{allow_server_page, navigate, open_main, server_url};
use crate::mobile::{claim, keychain};

pub async fn start_pairing(app: &AppHandle, target: PairTarget) -> Result<(), String> {
    let state = app.state::<MobileState>();
    let _claim = state
        .claim
        .try_lock()
        .map_err(|_| "A pairing is already in progress.")?;
    let url = server_url(&target.origin)?;

    keychain::prepare_pairing_storage(&state.storage)?;

    state.switch(
        claim::claim(target).await,
        keychain::read_pairing,
        keychain::restore_pairing,
        |grant| allow_server_page(app, grant),
        || match app.get_webview_window(crate::mobile::window::MAIN) {
            Some(_) => navigate(app, url),
            None => open_main(app, tauri::WebviewUrl::External(url)).map(|_| ()),
        },
    )
}

/* the bundled pair page; never a server page */
#[tauri::command]
pub async fn mobile_pair(app: AppHandle, webview: Webview, link: String) -> Result<(), String> {
    if !webview.url().is_ok_and(|url| is_local(&url)) {
        return Err("Pairing is only available on the bundled page.".to_owned());
    }

    start_pairing(&app, parse_pair_target(&link)?).await
}

fn grants(scope: &CommandScope<Grant>) -> Vec<Grant> {
    scope
        .allows()
        .iter()
        .map(|grant| grant.as_ref().clone())
        .collect()
}

/* tokens only from the paired server's own page */
#[tauri::command]
pub fn mobile_page_token(
    webview: Webview,
    state: State<'_, MobileState>,
    scope: CommandScope<Grant>,
) -> Result<Option<String>, String> {
    let page = webview.url().map_err(|_| "Cannot read the page origin.")?;

    state.with_grant(&page, &grants(&scope), |pairing| Ok(pairing.token.clone()))
}

#[tauri::command]
pub fn mobile_store_token(
    webview: Webview,
    state: State<'_, MobileState>,
    scope: CommandScope<Grant>,
    token: Option<String>,
) -> Result<(), String> {
    let page = webview.url().map_err(|_| "Cannot read the page origin.")?;
    let token = token
        .map(|token| token.trim().to_owned())
        .filter(|token| !token.is_empty());

    guarded(&state.storage, || {
        state.with_grant(&page, &grants(&scope), |pairing| {
            let mut next = pairing.clone();

            next.token = token;
            keychain::save_pairing(&next)?;
            *pairing = next;
            Ok(())
        })
    })
}

#[tauri::command]
pub fn haptic(
    app: AppHandle,
    webview: Webview,
    state: State<'_, MobileState>,
    scope: CommandScope<Grant>,
    kind: Haptic,
) -> Result<(), String> {
    let page = webview.url().map_err(|_| "Cannot read the page origin.")?;
    let grants = grants(&scope);

    state.with_grant(&page, &grants, |_| Ok(()))?;
    let callback_app = app.clone();

    app.run_on_main_thread(move || {
        let Ok(page) = webview.url() else {
            return;
        };

        let _result = callback_app
            .state::<MobileState>()
            .with_grant(&page, &grants, |_| {
                fire(kind);
                Ok(())
            });
    })
    .map_err(|_| "Cannot schedule haptic feedback.".to_owned())
}
