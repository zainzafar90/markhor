use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Haptic {
    Send,
    Stop,
    Approve,
}

#[cfg(target_os = "ios")]
#[allow(deprecated)]
pub fn fire(kind: Haptic) {
    use objc2::MainThreadMarker;
    use objc2_ui_kit::{
        UIImpactFeedbackGenerator, UIImpactFeedbackStyle, UINotificationFeedbackGenerator,
        UINotificationFeedbackType,
    };

    let Some(mtm) = MainThreadMarker::new() else {
        log::warn!("haptic skipped: not on the main thread");
        return;
    };

    match kind {
        Haptic::Send | Haptic::Stop => {
            let style = match kind {
                Haptic::Send => UIImpactFeedbackStyle::Light,
                _ => UIImpactFeedbackStyle::Medium,
            };
            let generator = UIImpactFeedbackGenerator::initWithStyle(mtm.alloc(), style);

            generator.impactOccurred();
        }
        Haptic::Approve => {
            UINotificationFeedbackGenerator::new(mtm)
                .notificationOccurred(UINotificationFeedbackType::Success);
        }
    }
}

#[cfg(target_os = "android")]
pub fn fire(kind: Haptic) {
    let name = match kind {
        Haptic::Send => "send",
        Haptic::Stop => "stop",
        Haptic::Approve => "approve",
    };

    tauri_plugin_markhor_android::vibrate(name);
}

#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn fire(_kind: Haptic) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_sends_snake_case_kinds() {
        let kind: Result<Haptic, _> = serde_json::from_str("\"approve\"");

        assert_eq!(kind.ok(), Some(Haptic::Approve));
        assert!(serde_json::from_str::<Haptic>("\"explode\"").is_err());
    }
}
