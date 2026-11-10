use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::shell::state::Shell;
use crate::updates::commands::{UpdaterHandle, begin_check, ready_config, run_check};
use crate::updates::state::UpdateState;

pub const CHECK_UPDATES: &str = "check-for-updates";

const NOT_SET_UP: &str = "Updates are not set up in this build of Markhor.";

pub fn message_for(state: &UpdateState) -> (MessageDialogKind, String) {
    match state {
        UpdateState::NotSetUp => (MessageDialogKind::Info, NOT_SET_UP.to_owned()),
        UpdateState::UpToDate => (MessageDialogKind::Info, "Markhor is up to date.".to_owned()),
        UpdateState::Available { version, .. } => (
            MessageDialogKind::Info,
            format!("Markhor {version} is available. Install it from Markhor's settings."),
        ),
        UpdateState::Failed { reason } => (MessageDialogKind::Error, reason.clone()),
        _ => (
            MessageDialogKind::Info,
            "An update is already in progress.".to_owned(),
        ),
    }
}

fn show(app: &AppHandle, state: &UpdateState) {
    let (kind, text) = message_for(state);

    app.dialog().message(text).kind(kind).show(|_| {});
}

async fn check(app: &AppHandle) -> UpdateState {
    let handle = app.state::<UpdaterHandle>();
    let shell = app.state::<Shell>();

    match ready_config(&shell) {
        Ok(None) => UpdateState::NotSetUp,
        Err(reason) => UpdateState::Failed { reason },
        Ok(Some(ready)) => match begin_check(&handle) {
            Ok(()) => run_check(app, &handle, ready).await,
            Err(reason) => UpdateState::Failed { reason },
        },
    }
}

/* one check per click; no network unless set up */
pub fn check_from_menu(app: &AppHandle) {
    let app = app.clone();

    tauri::async_runtime::spawn(async move {
        let state = check(&app).await;

        show(&app, &state);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_set_up_says_so_plainly() {
        assert_eq!(message_for(&UpdateState::NotSetUp).1, NOT_SET_UP);
    }

    #[test]
    fn available_names_the_version() {
        let state = UpdateState::Available {
            version: "1.2.3".to_owned(),
            notes: None,
        };

        assert!(message_for(&state).1.contains("1.2.3"));
    }

    #[test]
    fn failure_shows_its_reason_as_an_error() {
        let state = UpdateState::Failed {
            reason: "offline".to_owned(),
        };
        let (kind, text) = message_for(&state);

        assert!(matches!(kind, MessageDialogKind::Error));
        assert_eq!(text, "offline");
    }
}
