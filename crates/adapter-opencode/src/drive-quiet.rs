use std::time::Duration;

use tokio::time::Instant;

use crate::drive::{Driver, Outcome};
use crate::http::Endpoint;
use crate::sse::EventStream;

const PROBE_LIMIT: Duration = Duration::from_secs(5);
const INFO_PATH: &str = "/api/info";

impl Driver {
    /* the later of the last frame and check */
    pub(crate) fn quiet_deadline(&self, stream: &EventStream) -> Instant {
        stream.heard().max(self.quiet_checked) + self.timeouts.quiet
    }

    /* a stopped server still accepts connections */
    pub(crate) async fn on_quiet(&mut self, stream: &mut EventStream) -> Option<Outcome> {
        if self.quiet_deadline(stream) > Instant::now() {
            return None;
        }

        if answers(&self.live.endpoint).await {
            self.quiet_checked = Instant::now();
            self.live.usage.clear_hung();

            /* heartbeats stopped though the server answers: a dead stream */
            tracing::warn!(session = %self.api.session, "opencode event stream went quiet; reconnecting");

            return self.reopen(stream).await;
        }

        tracing::warn!(session = %self.api.session, "opencode server stopped answering");
        self.live.usage.mark_hung();

        Some(Outcome::NoResult(Some(format!(
            "The OpenCode server stopped answering: no events for {:?} and no reply to a health check within {PROBE_LIMIT:?}",
            self.timeouts.quiet
        ))))
    }
}

impl Driver {
    /* the bus never replays missed events */
    pub(crate) async fn reopen(&mut self, stream: &mut EventStream) -> Option<Outcome> {
        match self.recover().await {
            Ok((fresh, step)) => {
                *stream = fresh;

                if let Some(outcome) = self.apply_missed().await {
                    return Some(outcome);
                }

                self.apply(step).await
            }
            Err(reason) => Some(Outcome::NoResult(reason)),
        }
    }
}

/* any HTTP reply proves it alive */
async fn answers(endpoint: &Endpoint) -> bool {
    endpoint
        .call("GET", INFO_PATH, None, None, PROBE_LIMIT)
        .await
        .is_ok()
}
