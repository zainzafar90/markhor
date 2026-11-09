use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

use crate::server::choice::pair_candidate;
use crate::shell::attach::attach_or_fail;
use crate::shell::deep_link::PairLink;
use crate::shell::state::Shell;

/* a link from outside pairs only after a yes */
pub fn confirm_pair(app: &AppHandle, pair: PairLink) {
    let app = app.clone();
    let question = format!("Pair Markhor with {}?", pair.origin);

    app.dialog()
        .message(question)
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Pair".to_owned(),
            "Cancel".to_owned(),
        ))
        .show(move |agreed| {
            if agreed {
                tauri::async_runtime::spawn(start_pairing(app, pair));
            }
        });
}

async fn start_pairing(app: AppHandle, pair: PairLink) {
    let client = app.state::<Shell>().client.clone();

    match pair_candidate(&client, &pair.link).await {
        Ok((candidate, link)) => attach_or_fail(&app, candidate, link),
        Err(error) => {
            log::warn!("pairing link: {error}");
            app.dialog()
                .message(format!("Cannot pair with {}: {error}.", pair.origin))
                .show(|_| {});
        }
    }
}
