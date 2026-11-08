use std::collections::HashSet;

use tokio::task::{JoinError, JoinSet};

use crate::drive::Driver;
use crate::form::PendingForm;

/* what a reply task was answering */
pub(crate) enum Kind {
    Question,
    Permission,
    Form(PendingForm),
}

pub(crate) struct Replied {
    pub id: String,
    pub kind: Kind,
    pub landed: bool,
}

/* replies run beside the loop; ids tracked to avoid doubles */
#[derive(Default)]
pub(crate) struct Replies {
    pub tasks: JoinSet<Replied>,
    pub inflight: HashSet<String>,
}

impl Driver {
    pub(crate) async fn on_replied(&mut self, done: Result<Replied, JoinError>) {
        let replied = match done {
            Ok(replied) => replied,
            Err(error) => {
                tracing::warn!(%error, "opencode ask reply task failed");

                return;
            }
        };

        self.replies.inflight.remove(&replied.id);

        match (replied.kind, replied.landed) {
            (Kind::Question, false) => {
                tracing::warn!(id = %replied.id, "an unsupported opencode question stays open");

                return;
            }
            (Kind::Permission, true) => {
                self.pending.remove(&replied.id);
                self.unsettled.remove(&replied.id);
            }
            (Kind::Form(_), true) | (Kind::Question, true) => {
                self.unsettled.remove(&replied.id);
            }
            (Kind::Form(form), false) => {
                /* a listing may have shown it gone */
                if self.unsettled.contains_key(&replied.id) {
                    self.forms.insert(replied.id, form);
                }
            }
            (Kind::Permission, false) => {}
        }

        self.release_steers().await;
    }
}
