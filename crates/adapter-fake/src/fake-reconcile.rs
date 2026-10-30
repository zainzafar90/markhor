use std::sync::Mutex;

use markhor_contract::reconcile::{ReconcileRequest, Reconciled, unsupported};
use tokio::sync::oneshot;

use crate::fake_adapter::FakeAdapter;
use crate::fake_lock::lock;

pub const RECONCILE_DIRECTIVE: &str = "[fake:reconcile=";
pub const RECONCILE_ENV: &str = "MARKHOR_FAKE_RECONCILE";

/* what the fake's history implies for a prompt */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcilePlan {
    Answer(Reconciled),
    Hang,
}

impl FakeAdapter {
    /* answers every reconcile that hangs, late */
    pub fn answer_hanging(&self, answer: Reconciled) {
        for sender in lock(&self.hanging).drain(..) {
            let _ = sender.send(answer.clone());
        }
    }

    /* the prompt scripts the answer */
    pub(crate) fn answer_reconcile(
        &self,
        request: ReconcileRequest,
    ) -> oneshot::Receiver<Reconciled> {
        let plan = self
            .reconcile_override
            .clone()
            .or_else(|| plan_from_prompt(&request.prompt));

        lock(&self.reconciles).push(request);

        answer_plan(plan, &self.hanging)
    }
}

pub fn env_plan() -> Result<Option<ReconcilePlan>, String> {
    match markhor_contract::env_names::var(RECONCILE_ENV) {
        Ok(body) => plan_from_body(&body)
            .map(Some)
            .ok_or_else(|| format!("{RECONCILE_ENV}={body} is not a reconcile answer")),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("{RECONCILE_ENV}: {error}")),
    }
}

/* a hang parks its sender until drop */
pub fn answer_plan(
    plan: Option<ReconcilePlan>,
    hanging: &Mutex<Vec<oneshot::Sender<Reconciled>>>,
) -> oneshot::Receiver<Reconciled> {
    match plan {
        Some(ReconcilePlan::Answer(answer)) => answered(answer),
        Some(ReconcilePlan::Hang) => {
            let (sender, receiver) = oneshot::channel();

            lock(hanging).push(sender);

            receiver
        }
        None => unsupported(),
    }
}

/* [fake:reconcile=OUTCOME] or [fake:reconcile=completed:TEXT] */
pub fn plan_from_prompt(prompt: &str) -> Option<ReconcilePlan> {
    let start = prompt.find(RECONCILE_DIRECTIVE)? + RECONCILE_DIRECTIVE.len();
    let rest = &prompt[start..];

    plan_from_body(&rest[..rest.find(']')?])
}

/* OUTCOME or completed:TEXT */
pub fn plan_from_body(body: &str) -> Option<ReconcilePlan> {
    let (outcome, text) = match body.split_once(':') {
        Some((outcome, text)) => (outcome, Some(text.to_owned())),
        None => (body, None),
    };
    let evidence = format!("fake history says {outcome}");
    let answer = match outcome {
        "not_started" => Reconciled::NotStarted { evidence },
        "completed" => Reconciled::Completed { evidence, text },
        "interrupted" => Reconciled::Interrupted {
            evidence,
            text: None,
        },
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
        assert_eq!(
            plan_from_body("not_started"),
            Some(ReconcilePlan::Answer(Reconciled::NotStarted {
                evidence: "fake history says not_started".to_owned(),
            }))
        );
    }

    #[test]
    fn the_old_zenro_variable_name_still_scripts_the_answer() {
        /* only this test touches the old name */
        unsafe { std::env::set_var("ZENRO_FAKE_RECONCILE", "hang") };
        let plan = env_plan();
        unsafe { std::env::remove_var("ZENRO_FAKE_RECONCILE") };

        assert_eq!(plan, Ok(Some(ReconcilePlan::Hang)));
    }
}
