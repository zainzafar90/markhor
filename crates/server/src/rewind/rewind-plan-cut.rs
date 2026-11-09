use markhor_contract::adapter::{CutError, CutQuery, SessionCut};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_cut::StoredCut;

use crate::handoff::rewind::Back;
use crate::rewind::plan::Facts;
use crate::rewind::service::Rewinds;

pub enum CutPlan {
    Ready(StoredCut),
    Untouched,
    Unavailable(String),
}

/* the session the shown turns live in now */
fn source_session(facts: &Facts) -> Option<NativeSessionId> {
    if matches!(facts.back, Back::To { .. }) {
        return facts.session.clone();
    }

    match &facts.pending {
        Some(StoredCut::Fork {
            source_session_id, ..
        }) => Some(source_session_id.clone()),
        _ => facts.session.clone(),
    }
}

fn fresh_session() -> NativeSessionId {
    NativeSessionId(uuid::Uuid::now_v7().to_string())
}

pub async fn plan_cut(rewinds: &Rewinds, facts: &Facts) -> CutPlan {
    if let Back::Blocked(reason) = &facts.back {
        return CutPlan::Unavailable(reason.clone());
    }

    if let Back::To { switched, .. } = &facts.back
        && switched.session.resume_session_id.is_none()
    {
        return CutPlan::Ready(StoredCut::Fresh {
            new_session_id: switched.session.native_session_id.clone(),
        });
    }

    if matches!(facts.back, Back::To { unseen: true, .. }) && facts.pending.is_none() {
        return CutPlan::Untouched;
    }

    if facts.first_turn {
        return CutPlan::Ready(StoredCut::Fresh {
            new_session_id: fresh_session(),
        });
    }

    let Some(adapter) = rewinds.adapters.get(facts.harness).cloned() else {
        return CutPlan::Unavailable("this agent is not enabled on the server".to_owned());
    };

    if !adapter.capabilities().fork {
        let name = facts.harness.as_str();

        return CutPlan::Unavailable(format!("{name} cannot rewind a chat yet"));
    }

    let Some(source) = source_session(facts) else {
        return CutPlan::Unavailable("this chat has no agent session yet".to_owned());
    };

    let query = CutQuery {
        cwd: facts.cwd.clone(),
        native_session_id: source.clone(),
        drops_run: facts.turn.run_id,
        kept_ref: facts.previous_ref.clone(),
        dropped_ref: facts.turn_ref.clone(),
        kept_run: None,
        later_runs: Vec::new(),
        later_refs: Vec::new(),
        config_dir: facts.config_dir.clone(),
    };

    let resolved = tokio::task::spawn_blocking(move || adapter.resolve_cut(query)).await;

    match resolved {
        Ok(Ok(keep_until)) => CutPlan::Ready(StoredCut::Fork {
            source_session_id: source,
            cut: SessionCut {
                drops_run: Some(facts.turn.run_id),
                keep_until,
                new_session_id: fresh_session(),
                single: facts.turns == 1,
            },
        }),
        Ok(Err(error)) => CutPlan::Unavailable(cut_reason(&error)),
        Err(join) => CutPlan::Unavailable(format!("the cut check failed: {join}")),
    }
}

fn cut_reason(error: &CutError) -> String {
    error.to_string()
}
