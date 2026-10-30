use markhor_contract::adapter::Adapter;
use markhor_contract::reconcile::Reconciled;

use crate::fake_pi::{fake, fast_timeouts};
use crate::reconcile::{request, write_history};

#[tokio::test]
async fn shown_text_is_removed_from_the_recovered_reply() {
    let fake = fake("turn", "text-turn.jsonl");

    write_history(&fake, "Say hello", "stop");

    let mut request = request(&fake, "Say hello", true);

    request.shown_text = "Recovered ".to_owned();

    let result = fake
        .adapter(fast_timeouts())
        .reconcile(request)
        .unwrap()
        .await
        .unwrap();

    assert!(matches!(result, Reconciled::Completed { text: Some(text), .. } if text == "answer"));
}
