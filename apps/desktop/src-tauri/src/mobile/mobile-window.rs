use tauri::ipc::CapabilityBuilder;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

use crate::mobile::external::{external_url, has_credential_fragment};
use crate::mobile::policy::{is_local, require_secure_server};
use crate::mobile::state::{Grant, MobileState};
use crate::server::entry::shell_entry_pattern;
use crate::server::origin::chat_url;

pub const MAIN: &str = "main";
const PAGE_BRIDGE: &str = include_str!("mobile-bridge.js");

pub fn open_outside(app: &AppHandle, url: &Url) {
    let Ok(url) = external_url(url.clone()) else {
        log::warn!("refused external link: unsupported or credential-bearing URL");
        return;
    };

    if app.opener().open_url(url.as_str(), None::<&str>).is_err() {
        log::warn!("cannot open external link");
    }
}

pub fn server_url(origin: &str) -> Result<Url, String> {
    let url = chat_url(origin, None)?;

    require_secure_server(&url, cfg!(debug_assertions))?;
    Ok(url)
}

/* any frame; refused loads never reach Safari */
fn decide(app: &AppHandle, url: &Url) -> bool {
    if has_credential_fragment(url) {
        return false;
    }

    if is_local(url) {
        return true;
    }

    let paired = app.state::<MobileState>().origin();

    if require_secure_server(url, cfg!(debug_assertions)).is_ok()
        && paired.as_deref() == Some(url.origin().ascii_serialization().as_str())
    {
        return true;
    }

    log::warn!("refused a {} navigation inside the app", url.scheme());
    false
}

pub fn navigate(app: &AppHandle, url: Url) -> Result<(), String> {
    let window = app
        .get_webview_window(MAIN)
        .ok_or_else(|| "the app window is missing".to_owned())?;

    window
        .navigate(url)
        .map_err(|error| format!("cannot load the page: {error}"))
}

pub fn open_main(app: &AppHandle, start: WebviewUrl) -> Result<WebviewWindow, String> {
    let navigation_app = app.clone();
    let popup_app = app.clone();

    WebviewWindowBuilder::new(app, MAIN, start)
        .initialization_script(PAGE_BRIDGE)
        .on_navigation(move |url| decide(&navigation_app, url))
        .on_new_window(move |url, _features| {
            open_outside(&popup_app, &url);
            NewWindowResponse::Deny
        })
        .build()
        .map_err(|error| format!("cannot open the app window: {error}"))
}

/* only this exact origin may call commands */
fn server_capability(grant: &Grant) -> CapabilityBuilder {
    let origin = &grant.origin;

    CapabilityBuilder::new(format!("mobile-server-{}", grant.generation))
        .local(false)
        .remote(shell_entry_pattern(origin))
        .window(MAIN)
        .permission_scoped(
            "allow-mobile-page-token",
            vec![grant.clone()],
            Vec::<Grant>::new(),
        )
        .permission_scoped(
            "allow-mobile-store-token",
            vec![grant.clone()],
            Vec::<Grant>::new(),
        )
        .permission_scoped("allow-haptic", vec![grant.clone()], Vec::<Grant>::new())
}

pub fn allow_server_page(app: &AppHandle, grant: &Grant) -> Result<(), String> {
    app.add_capability(server_capability(grant))
        .map_err(|_| "Cannot authorize the paired page.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri::ipc::RuntimeCapability;

    #[test]
    fn remote_capability_excludes_local_pages_and_scopes_every_command() {
        let grant = Grant {
            origin: "https://server.test".to_owned(),
            generation: 7,
        };
        let tauri::utils::acl::capability::CapabilityFile::Capability(capability) =
            server_capability(&grant).build()
        else {
            panic!("expected one remote capability");
        };
        let capability = serde_json::to_value(capability).unwrap();

        assert_eq!(capability["local"], false);
        assert_eq!(
            capability["remote"]["urls"],
            serde_json::json!(["https://server.test/{index.html}?"])
        );
        assert_eq!(capability["windows"], serde_json::json!([MAIN]));

        let permissions = capability["permissions"].as_array().unwrap();

        assert_eq!(permissions.len(), 3);
        for permission in permissions {
            assert_eq!(permission["allow"], serde_json::json!([grant]));
        }
    }
}
