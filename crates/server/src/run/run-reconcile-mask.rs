use markhor_contract::harness::Harness;
use markhor_contract::reconcile::Reconciled;

use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::secrets::mask_fields::{agent_secrets, mask_clipped};
use crate::secrets::mask_stream::SecretMask;
use crate::store::handle::Store;

/* recovered text never shows a project secret */
pub fn mask_answer(answer: Reconciled, mask: &SecretMask) -> Reconciled {
    match answer {
        Reconciled::Completed { evidence, text } => Reconciled::Completed {
            evidence,
            text: text.map(|text| masked(mask, text)),
        },
        Reconciled::Interrupted { evidence, text } => Reconciled::Interrupted {
            evidence,
            text: text.map(|text| masked(mask, text)),
        },
        other => other,
    }
}

fn masked(mask: &SecretMask, mut text: String) -> String {
    mask_clipped(mask, &mut text);

    text
}

/* lookup failed: the text is dropped, not shown */
pub async fn mask_recovered(
    store: &Store,
    scope: &RunScope,
    harness: Harness,
    answer: Reconciled,
) -> Reconciled {
    if !has_text(&answer) {
        return answer;
    }

    match secrets_of(store, scope, harness).await {
        Ok(mask) => mask_answer(answer, &mask),
        Err(error) => {
            tracing::error!(run_id = %scope.run_id, %error, "secret lookup failed; recovered text dropped");

            without_text(answer)
        }
    }
}

fn without_text(answer: Reconciled) -> Reconciled {
    match answer {
        Reconciled::Completed { evidence, .. } => Reconciled::Completed {
            evidence,
            text: None,
        },
        Reconciled::Interrupted { evidence, .. } => Reconciled::Interrupted {
            evidence,
            text: None,
        },
        other => other,
    }
}

fn has_text(answer: &Reconciled) -> bool {
    matches!(
        answer,
        Reconciled::Completed { text: Some(_), .. } | Reconciled::Interrupted { text: Some(_), .. }
    )
}

async fn secrets_of(
    store: &Store,
    scope: &RunScope,
    harness: Harness,
) -> Result<SecretMask, OpError> {
    use crate::secrets::project_env::project_env;

    let id = scope.conversation_id;
    let folder = store
        .read(move |conn| crate::conversation::folder::chat_folder(conn, id))
        .await?;

    match folder.project {
        Some((_, root))
            if matches!(harness, Harness::Claude | Harness::Codex | Harness::Cursor) =>
        {
            Ok(agent_secrets(project_env(&root).await?.hidden()))
        }
        _ => Ok(SecretMask::default()),
    }
}

#[cfg(test)]
#[path = "run-reconcile-mask-tests.rs"]
mod tests;
