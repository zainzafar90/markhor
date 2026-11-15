use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSError, NSOperatingSystemVersion, NSProcessInfo, NSString};
use tauri::WebviewWindow;

const RULES: &str = include_str!("page-content-rules.json");
const IDENTIFIER: &str = "markhor.page-frames.v1";

/* older WebKit drops if-frame-url: blocks everything */
fn frame_rules_supported() -> bool {
    NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion {
        majorVersion: 14,
        minorVersion: 0,
        patchVersion: 0,
    })
}

fn add_to(web: &AnyObject, list: &AnyObject) {
    /* SAFETY: WKWebView getters and addContentRuleList: */
    unsafe {
        let configuration: Retained<AnyObject> = msg_send![web, configuration];
        let controller: Retained<AnyObject> = msg_send![&*configuration, userContentController];

        let _: () = msg_send![&*controller, addContentRuleList: list];
    }
}

fn compile_for(web: Retained<AnyObject>) -> Result<(), String> {
    let store_class = AnyClass::get(c"WKContentRuleListStore")
        .ok_or_else(|| "WKContentRuleListStore is missing".to_owned())?;
    /* SAFETY: class getter, nil checked below */
    let store: Option<Retained<AnyObject>> = unsafe { msg_send![store_class, defaultStore] };
    let store = store.ok_or_else(|| "no content rule list store".to_owned())?;
    let done = RcBlock::new(move |list: *mut AnyObject, error: *mut NSError| {
        /* SAFETY: WebKit passes a list or an error */
        match (unsafe { list.as_ref() }, unsafe { error.as_ref() }) {
            (Some(list), _) => add_to(&web, list),
            (None, Some(error)) => log::error!(
                "page frame rules did not compile: {}",
                error.localizedDescription()
            ),
            (None, None) => log::error!("page frame rules did not compile"),
        }
    });

    /* SAFETY: documented WKContentRuleListStore call */
    unsafe {
        let _: () = msg_send![
            &*store,
            compileContentRuleListForIdentifier: &*NSString::from_str(IDENTIFIER),
            encodedContentRuleList: &*NSString::from_str(RULES),
            completionHandler: &*done
        ];
    }

    Ok(())
}

/* page frames load only their content and the CDNs */
pub fn install(window: &WebviewWindow) {
    if !frame_rules_supported() {
        log::warn!("page frame rules need macOS 14; pages keep only their headers");
        return;
    }

    let result = window.with_webview(|webview| {
        /* SAFETY: wry hands over a live WKWebView */
        let web = unsafe { Retained::retain(webview.inner().cast::<AnyObject>()) };
        let outcome = web.map_or_else(|| Err("no web view".to_owned()), compile_for);

        if let Err(error) = outcome {
            log::error!("cannot install page frame rules: {error}");
        }
    });

    if let Err(error) = result {
        log::error!("cannot reach the web view for page frame rules: {error}");
    }
}
