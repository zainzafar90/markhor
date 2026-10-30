use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::ids::ConversationId;
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease};

use crate::fake_child::{CHILD_DIRECTIVE, ChildGroup};

/* dropping it stops the parked child */
pub struct FakeParked {
    child: Option<ChildGroup>,
    busy: bool,
}

impl FakeParked {
    pub fn alive(&mut self) -> bool {
        self.child.as_mut().is_none_or(ChildGroup::alive)
    }
}

impl Drop for FakeParked {
    fn drop(&mut self) {
        if let Some(child) = self.child.take() {
            child.stop();
        }
    }
}

pub struct ParkOnEnd {
    pub parking: Arc<Parking<FakeParked>>,
    pub conversation_id: ConversationId,
}

impl ParkOnEnd {
    pub fn park(self, child: Option<ChildGroup>) {
        self.parking
            .park(self.conversation_id, FakeParked { child, busy: false });
    }
}

pub struct Claimed {
    pub child: Option<ChildGroup>,
    pub warm: bool,
}

/* a live parked turn wins over a spawn */
pub fn claim_child(
    parking: &Parking<FakeParked>,
    request: &TurnRequest,
) -> Result<Claimed, AdapterError> {
    if let Some(mut parked) = parking.take(request.conversation_id)
        && parked.alive()
    {
        return Ok(Claimed {
            child: parked.child.take(),
            warm: true,
        });
    }

    let child = request
        .text
        .contains(CHILD_DIRECTIVE)
        .then(ChildGroup::spawn)
        .transpose()?;

    Ok(Claimed { child, warm: false })
}

/* taken now; the child stops off the runtime */
pub fn release_parked(
    parking: &Parking<FakeParked>,
    hangs: &AtomicBool,
    conversation_id: ConversationId,
) -> WarmRelease {
    if hangs.load(Ordering::SeqCst) {
        return Box::pin(std::future::pending());
    }

    let parked = parking.take(conversation_id);

    Box::pin(async move {
        tokio::task::spawn_blocking(move || drop(parked))
            .await
            .map_err(|join| format!("fake release failed: {join}"))
    })
}

pub fn parked_activity(
    parking: &Parking<FakeParked>,
    conversation_id: ConversationId,
) -> Option<WarmActivity> {
    parking.inspect(conversation_id, |parked| WarmActivity {
        busy: parked.busy,
        last_output: None,
    })
}

pub fn mark_busy(parking: &Parking<FakeParked>, conversation_id: ConversationId, busy: bool) {
    parking.inspect(conversation_id, |parked| parked.busy = busy);
}
