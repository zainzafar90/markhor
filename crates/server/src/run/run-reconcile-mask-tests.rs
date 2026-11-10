use markhor_contract::reconcile::Reconciled;

use super::{hidden_answer, mask_answer};
use crate::secrets::mask_fields::agent_secrets;

const SECRET: &str = "ghp_0123456789abcdef";

#[test]
fn recovered_text_hides_a_secret_and_a_cut_secret_start() {
    let mask = agent_secrets(&[SECRET.to_owned()]);
    let answer = Reconciled::Completed {
        evidence: "found".into(),
        text: Some("a ghp_0123456789abcdef b ghp_01…".into()),
    };

    let Reconciled::Completed { text, .. } = mask_answer(answer, &mask) else {
        panic!("outcome changed");
    };

    assert_eq!(text.as_deref(), Some("a *** b ***…"));
}

#[test]
fn evidence_and_reasons_are_masked_in_every_outcome() {
    let mask = agent_secrets(&[SECRET.to_owned()]);
    let said = format!("codex turn t failed: bad key {SECRET}");
    let answers = [
        Reconciled::NotStarted {
            evidence: said.clone(),
        },
        Reconciled::Completed {
            evidence: said.clone(),
            text: None,
        },
        Reconciled::Interrupted {
            evidence: said.clone(),
            text: None,
        },
        Reconciled::Unknown { reason: said },
    ];

    for answer in answers {
        let shown = format!("{:?}", mask_answer(answer, &mask));

        assert!(!shown.contains("0123") && shown.contains("***"), "{shown}");
    }
}

#[test]
fn without_a_mask_no_recovered_string_survives() {
    let answer = Reconciled::Interrupted {
        evidence: format!("codex turn t failed: {SECRET}"),
        text: Some(SECRET.into()),
    };
    let hidden = hidden_answer(answer);
    let shown = format!("{hidden:?}");

    assert!(!shown.contains("0123"), "{shown}");
    assert!(matches!(hidden, Reconciled::Interrupted { text: None, .. }));
}
