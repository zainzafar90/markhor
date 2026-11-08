use tauri::AppHandle;

#[cfg(target_vendor = "apple")]
pub fn clear_legacy_data(
    app: &AppHandle,
    ready: fn(&AppHandle) -> Result<(), String>,
) -> Result<(), String> {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    use crate::mobile::keychain;

    match keychain::website_data_cleaned() {
        Ok(true) => return ready(app),
        Ok(false) => {}
        Err(_) => log::warn!("cannot read website data migration state; retrying cleanup"),
    }

    let app = app.clone();

    app.clone()
        .run_on_main_thread(move || {
            let completion = block2::RcBlock::new(move || {
                if keychain::mark_website_data_cleaned().is_err() {
                    log::warn!("cannot record website data migration; cleanup will retry");
                }

                if ready(&app).is_err() {
                    log::error!("cannot start mobile app after website data cleanup");
                }
            });

            /* SAFETY: WebKit class calls on live objects */
            unsafe {
                let store: Retained<AnyObject> =
                    msg_send![class!(WKWebsiteDataStore), defaultDataStore];
                let types: Retained<AnyObject> =
                    msg_send![class!(WKWebsiteDataStore), allWebsiteDataTypes];
                let since: Retained<AnyObject> = msg_send![class!(NSDate), distantPast];

                let _: () = msg_send![&store,
                    removeDataOfTypes: &*types,
                    modifiedSince: &*since,
                    completionHandler: &*completion
                ];
            }
        })
        .map_err(|_| "Cannot schedule legacy website data cleanup.".to_owned())
}

/* android has no legacy storage */
#[cfg(target_os = "android")]
pub fn clear_legacy_data(
    app: &AppHandle,
    ready: fn(&AppHandle) -> Result<(), String>,
) -> Result<(), String> {
    ready(app)
}

#[cfg(not(any(target_vendor = "apple", target_os = "android")))]
pub fn clear_legacy_data(
    _app: &AppHandle,
    _ready: fn(&AppHandle) -> Result<(), String>,
) -> Result<(), String> {
    Err("Legacy website data cleanup is unavailable on this platform.".to_owned())
}
