use markhor_contract::reconcile::Reconciled;

use super::mask_answer;
use crate::secrets::mask_fields::agent_secrets;

#[test]
fn recovered_text_hides_a_secret_and_a_cut_secret_start() {
    let mask = agent_secrets(&["ghp_0123456789abcdef".to_owned()]);
    let answer = Reconciled::Completed {
        evidence: "found".into(),
        text: Some("a ghp_0123456789abcdef b ghp_01…".into()),
    };

    let Reconciled::Completed { text, .. } = mask_answer(answer, &mask) else {
        panic!("outcome changed");
    };

    assert_eq!(text.as_deref(), Some("a *** b ***…"));
}
