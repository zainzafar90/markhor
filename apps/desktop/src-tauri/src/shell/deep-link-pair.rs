use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

use crate::server::choice::pair_candidate;
use crate::shell::attach::attach_or_fail;
use crate::shell::deep_link::PairLink;
use crate::shell::state::Shell;

/* outside links pair only after a yes */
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
    let (client, ticket) = {
        let shell = app.state::<Shell>();
        (shell.client.clone(), shell.fence.begin())
    };

    match pair_candidate(&client, &pair.link).await {
        Ok((candidate, link)) => attach_or_fail(&app, ticket, candidate, link),
        Err(error) if !app.state::<Shell>().fence.is_current(ticket) => {
            log::info!("stale pairing link: {error}");
        }
        Err(error) => {
            log::warn!("pairing link: {error}");
            app.dialog()
                .message(format!("Cannot pair with {}: {error}.", pair.origin))
                .show(|_| {});
        }
    }
}
