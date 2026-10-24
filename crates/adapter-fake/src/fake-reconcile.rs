use tokio::sync::oneshot;
use zenro_contract::reconcile::Reconciled;

pub const RECONCILE_DIRECTIVE: &str = "[fake:reconcile=";

/* what the fake's history implies for a prompt */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcilePlan {
    Answer(Reconciled),
    Hang,
}

/* [fake:reconcile=OUTCOME] or [fake:reconcile=completed:TEXT] */
pub fn plan_from_prompt(prompt: &str) -> Option<ReconcilePlan> {
    let start = prompt.find(RECONCILE_DIRECTIVE)? + RECONCILE_DIRECTIVE.len();
    let rest = &prompt[start..];
    let body = &rest[..rest.find(']')?];
    let (outcome, text) = match body.split_once(':') {
        Some((outcome, text)) => (outcome, Some(text.to_owned())),
        None => (body, None),
    };
    let evidence = format!("fake history says {outcome}");
    let answer = match outcome {
        "not_started" => Reconciled::NotStarted { evidence },
        "completed" => Reconciled::Completed { evidence, text },
        "interrupted" => Reconciled::Interrupted { evidence },
        "unknown" => Reconciled::Unknown { reason: evidence },
        "hang" => return Some(ReconcilePlan::Hang),
        _ => return None,
    };

    Some(ReconcilePlan::Answer(answer))
}

pub fn answered(answer: Reconciled) -> oneshot::Receiver<Reconciled> {
    let (sender, receiver) = oneshot::channel();
    let _ = sender.send(answer);

    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_directive_scripts_the_answer() {
        assert_eq!(
            plan_from_prompt("x [fake:reconcile=completed:Done here] y"),
            Some(ReconcilePlan::Answer(Reconciled::Completed {
                evidence: "fake history says completed".to_owned(),
                text: Some("Done here".to_owned()),
            }))
        );
        assert_eq!(
            plan_from_prompt("[fake:reconcile=hang]"),
            Some(ReconcilePlan::Hang)
        );
        assert_eq!(plan_from_prompt("[fake:reconcile=nope]"), None);
        assert_eq!(plan_from_prompt("plain prompt"), None);
    }
}
