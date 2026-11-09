/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts (boundaryAfter) */
use markhor_adapter_opencode::prompt_message_id;
use markhor_contract::adapter::{Adapter, CutError, CutPoint, CutQuery};
use markhor_contract::ids::{NativeSessionId, RunId};
use serde_json::json;

use crate::fake_opencode::{FakeOpenCode, fake_with, fast_timeouts};

/* history: first prompt, answer, idle, second prompt, answer */
fn world() -> (FakeOpenCode, RunId, RunId) {
    let (first, second) = (RunId::new_v7(), RunId::new_v7());
    let ids = json!({ "p1": prompt_message_id(first), "p2": prompt_message_id(second) });

    (
        fake_with("fork-tail", json!({ "fill": ids })),
        first,
        second,
    )
}

fn query(fake: &FakeOpenCode, kept: RunId, drops: RunId, later: Vec<RunId>) -> CutQuery {
    CutQuery {
        cwd: fake.cwd.display().to_string(),
        native_session_id: NativeSessionId("ses_existing1".into()),
        drops_run: drops,
        kept_ref: None,
        dropped_ref: None,
        kept_run: Some(kept),
        later_runs: later,
        later_refs: Vec::new(),
        config_dir: None,
    }
}

async fn cut_of(fake: &FakeOpenCode, query: CutQuery) -> Result<CutPoint, CutError> {
    let adapter = fake.adapter(fast_timeouts());

    tokio::task::spawn_blocking(move || adapter.resolve_cut(query))
        .await
        .unwrap()
}

#[tokio::test]
async fn a_cut_skips_a_next_run_opencode_never_received() {
    let (fake, first, second) = world();
    let unsent = RunId::new_v7();
    let query = query(&fake, first, unsent, vec![unsent, second]);

    assert_eq!(
        cut_of(&fake, query).await,
        Ok(Some(prompt_message_id(second)))
    );
}

#[tokio::test]
async fn a_cut_after_the_newest_turn_has_no_boundary() {
    let (fake, _, second) = world();
    let query = query(&fake, second, RunId::new_v7(), Vec::new());

    assert_eq!(cut_of(&fake, query).await, Ok(None));
}

#[tokio::test]
async fn a_kept_turn_opencode_never_received_falls_back_to_the_dropped_prompt() {
    let (fake, _, second) = world();
    let query = query(&fake, RunId::new_v7(), second, vec![second]);

    assert_eq!(
        cut_of(&fake, query).await,
        Ok(Some(prompt_message_id(second)))
    );
}

#[tokio::test]
async fn a_session_opencode_lost_cannot_be_cut() {
    let (fake, first, second) = world();
    let mut query = query(&fake, first, second, vec![second]);

    query.native_session_id = NativeSessionId("ses_gone1".into());

    assert!(matches!(
        cut_of(&fake, query).await,
        Err(CutError::NotFound(_))
    ));
}
