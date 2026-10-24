use serde_json::json;

use crate::drive::{Driver, Outcome};
use crate::normalize::Step;
use crate::wire::parse_frame;

impl Driver {
    /* asks sent while the stream was down */
    pub(crate) async fn apply_missed(&mut self) -> Option<Outcome> {
        for step in self.missed_permissions().await {
            if let Some(outcome) = self.apply(step).await {
                return Some(outcome);
            }
        }

        None
    }

    async fn missed_permissions(&mut self) -> Vec<Step> {
        let mut steps = Vec::new();

        for session in self.normalizer.watched_sessions() {
            let items = match self.api.list_permissions(&session).await {
                Ok(items) => items,
                Err(error) => {
                    tracing::warn!(%error, "could not list missed opencode permissions");

                    continue;
                }
            };

            for item in items {
                let event = json!({ "type": "permission.asked", "data": item });

                if let Some(frame) = parse_frame(&event) {
                    steps.push(self.normalizer.frame(frame));
                }
            }
        }

        steps
    }
}
