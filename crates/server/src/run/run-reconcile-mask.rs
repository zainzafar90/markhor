use markhor_contract::harness::Harness;
use markhor_contract::reconcile::Reconciled;

use crate::run::record::RunScope;
use crate::run::recovery_secrets::RecoverySecrets;
use crate::secrets::mask_fields::mask_clipped;
use crate::secrets::mask_stream::SecretMask;
use crate::store::handle::Store;

const HIDDEN: &str = "details hidden: the project secrets could not be read";

/* recovered strings never show a project secret */
pub fn mask_answer(answer: Reconciled, mask: &SecretMask) -> Reconciled {
    let clip = |text: String| masked(mask, text);

    match answer {
        Reconciled::NotStarted { evidence } => Reconciled::NotStarted {
            evidence: clip(evidence),
        },
        Reconciled::Completed { evidence, text } => Reconciled::Completed {
            evidence: clip(evidence),
            text: text.map(clip),
        },
        Reconciled::Interrupted { evidence, text } => Reconciled::Interrupted {
            evidence: clip(evidence),
            text: text.map(clip),
        },
        Reconciled::Unknown { reason } => Reconciled::Unknown {
            reason: clip(reason),
        },
    }
}

fn masked(mask: &SecretMask, mut text: String) -> String {
    mask_clipped(mask, &mut text);

    text
}

/* no mask: every recovered string is replaced */
pub fn mask_or_hide(
    scope: &RunScope,
    answer: Reconciled,
    mask: Result<SecretMask, String>,
) -> Reconciled {
    match mask {
        Ok(mask) => mask_answer(answer, &mask),
        Err(error) => {
            tracing::error!(run_id = %scope.run_id, %error, "secret lookup failed; recovered details hidden");

            hidden_answer(answer)
        }
    }
}

pub fn hidden_answer(answer: Reconciled) -> Reconciled {
    let evidence = HIDDEN.to_owned();

    match answer {
        Reconciled::NotStarted { .. } => Reconciled::NotStarted { evidence },
        Reconciled::Completed { .. } => Reconciled::Completed {
            evidence,
            text: None,
        },
        Reconciled::Interrupted { .. } => Reconciled::Interrupted {
            evidence,
            text: None,
        },
        Reconciled::Unknown { .. } => Reconciled::Unknown { reason: evidence },
    }
}

pub async fn recovery_mask(
    store: &Store,
    scope: &RunScope,
    harness: Harness,
    secrets: &RecoverySecrets,
) -> Result<SecretMask, String> {
    let id = scope.conversation_id;
    let folder = store
        .read(move |conn| crate::conversation::folder::chat_folder(conn, id))
        .await
        .map_err(|error| error.to_string())?;

    match folder.project {
        Some((_, root))
            if matches!(harness, Harness::Claude | Harness::Codex | Harness::Cursor) =>
        {
            secrets.of(&root).await
        }
        _ => Ok(SecretMask::default()),
    }
}

#[cfg(test)]
#[path = "run-reconcile-mask-tests.rs"]
mod tests;
