use std::sync::OnceLock;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_foundation::{NSBundle, NSError, NSObject, NSObjectProtocol, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationResponse, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use tauri::AppHandle;

use crate::shell::deep_link::chat_id;
use crate::tracker::counts::Waiting;
use crate::window::actions::open_chat;

static READY: OnceLock<bool> = OnceLock::new();

pub struct NoticeIvars {
    app: AppHandle,
}

/* SAFETY: direct NSObject subclass, selectors match */
define_class!(
    #[unsafe(super(NSObject))]
    #[name = "MarkhorNoticeDelegate"]
    #[ivars = NoticeIvars]
    struct NoticeDelegate;

    /* SAFETY: subclass of NSObject, so it conforms */
    unsafe impl NSObjectProtocol for NoticeDelegate {}

    /* SAFETY: method signature matches the delegate selector */
    unsafe impl UNUserNotificationCenterDelegate for NoticeDelegate {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion: &block2::DynBlock<dyn Fn()>,
        ) {
            let id = response.notification().request().identifier().to_string();

            match chat_id(&id) {
                Ok(id) => open_chat(&self.ivars().app, id),
                Err(error) => log::warn!("notification {id}: {error}"),
            }

            completion.call(());
        }
    }
);

/* UserNotifications needs a real .app bundle */
fn bundled() -> bool {
    NSBundle::mainBundle()
        .bundlePath()
        .to_string()
        .ends_with(".app")
}

pub fn setup_notices(app: &AppHandle) {
    let ready = bundled();

    if ready {
        let delegate: Retained<NoticeDelegate> = {
            let this = NoticeDelegate::alloc().set_ivars(NoticeIvars { app: app.clone() });

            /* SAFETY: plain NSObject init */
            unsafe { msg_send![super(this), init] }
        };
        let center = UNUserNotificationCenter::currentNotificationCenter();

        center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        /* center holds it weakly; keep it forever */
        std::mem::forget(delegate);
    } else {
        log::info!("not running from a .app bundle; notifications are off");
    }

    let _ = READY.set(ready);
}

fn post(item: &Waiting) {
    let content = UNMutableNotificationContent::new();
    let title = if item.title.is_empty() {
        "A chat"
    } else {
        item.title.as_str()
    };

    content.setTitle(&NSString::from_str("Markhor needs you"));
    content.setBody(&NSString::from_str(&format!(
        "{title} is waiting for an answer."
    )));

    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(&item.conversation_id.to_string()),
        &content,
        None,
    );

    UNUserNotificationCenter::currentNotificationCenter()
        .addNotificationRequest_withCompletionHandler(&request, None);
}

/* asks once; macOS remembers the answer */
pub fn notify_waiting(fresh: &[Waiting]) {
    if READY.get() != Some(&true) {
        return;
    }

    let items = fresh.to_vec();
    let done = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
        if granted.as_bool() {
            items.iter().for_each(post);
        } else {
            log::info!("notifications are not allowed for Markhor");
        }
    });

    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &done,
        );
}
