use markhor_contract::adapter::Adapter;
use markhor_contract::reconcile::Reconciled;

use crate::fake_opencode::{fake, fast_timeouts};
use crate::reconcile::ask;

#[tokio::test]
async fn shown_text_is_removed_from_the_recovered_reply() {
    let fake = fake("history-completed");
    let mut request = ask(&fake, "ses_existing1", true);

    request.shown_text = "Hello ".to_owned();

    let result = fake
        .adapter(fast_timeouts())
        .reconcile(request)
        .unwrap()
        .await
        .unwrap();

    assert!(matches!(result, Reconciled::Completed { text: Some(text), .. } if text == "world"));
}
