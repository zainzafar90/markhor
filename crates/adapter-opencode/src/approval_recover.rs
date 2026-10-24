use serde_json::{Value, json};

use crate::drive::{Driver, Outcome};
use crate::normalize::Step;
use crate::wire::parse_frame;

impl Driver {
    /* asks sent while the stream was down */
    pub(crate) async fn apply_missed(&mut self) -> Option<Outcome> {
        for step in self.missed_asks().await {
            if let Some(outcome) = self.apply(step).await {
                return Some(outcome);
            }
        }

        None
    }

    async fn missed_asks(&mut self) -> Vec<Step> {
        let mut steps = Vec::new();

        for session in self.normalizer.watched_sessions() {
            for kind in ["permission", "form"] {
                let items = match self.api.list_pending(&session, kind).await {
                    Ok(items) => items,
                    Err(error) => {
                        tracing::warn!(%error, kind, "could not list missed opencode asks");

                        continue;
                    }
                };

                for item in items {
                    if let Some(frame) = parse_frame(&missed_frame(kind, item)) {
                        steps.push(self.normalizer.frame(frame));
                    }
                }
            }
        }

        steps
    }
}

/* the same shapes the bus sends */
fn missed_frame(kind: &str, item: Value) -> Value {
    match kind {
        "form" => json!({ "type": "form.created", "data": { "form": item } }),
        _ => json!({ "type": "permission.asked", "data": item }),
    }
}
