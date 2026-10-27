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

        self.release_steers().await;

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

                self.forget_gone(&session, kind, &items);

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

impl Driver {
    /* a listing that succeeds is the whole truth for its session and kind */
    fn forget_gone(&mut self, session: &str, kind: &str, items: &[Value]) {
        let listed: Vec<&str> = items
            .iter()
            .filter_map(|item| item.get("id").and_then(Value::as_str))
            .collect();

        let gone: Vec<String> = self
            .unsettled
            .iter()
            .filter(|(id, (owner, listing))| {
                owner == session && *listing == kind && !listed.contains(&id.as_str())
            })
            .map(|(id, _)| id.clone())
            .collect();

        for id in gone {
            self.unsettled.remove(&id);
            self.pending.remove(&id);
            self.forms.remove(&id);
        }
    }
}

/* the same shapes the bus sends */
fn missed_frame(kind: &str, item: Value) -> Value {
    match kind {
        "form" => json!({ "type": "form.created", "data": { "form": item } }),
        _ => json!({ "type": "permission.asked", "data": item }),
    }
}
