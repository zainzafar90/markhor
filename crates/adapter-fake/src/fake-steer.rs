use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use markhor_contract::adapter::{AdapterEvent, SteerInput};
use tokio::sync::mpsc;

use crate::fake_adapter::FakeAdapter;
use crate::fake_lock::lock;

#[derive(Default)]
pub struct FakeSteers {
    received: Arc<Mutex<Vec<SteerInput>>>,
    held: Arc<AtomicBool>,
}

impl FakeSteers {
    /* weak: a held sender keeps the turn open */
    pub fn listen(&self, events: &mpsc::Sender<AdapterEvent>) -> mpsc::Sender<SteerInput> {
        let (steers, mut inbox) = mpsc::channel::<SteerInput>(16);
        let events = events.downgrade();
        let received = self.received.clone();
        let held = self.held.clone();

        tokio::spawn(async move {
            while let Some(steer) = inbox.recv().await {
                let command_id = steer.command_id;

                lock(&received).push(steer);

                if held.load(Ordering::SeqCst) {
                    continue;
                }

                let Some(events) = events.upgrade() else {
                    return;
                };

                if events
                    .send(AdapterEvent::SteerDelivered { command_id })
                    .await
                    .is_err()
                {
                    return;
                }
            }
        });

        steers
    }
}

impl FakeAdapter {
    pub fn steers(&self) -> Vec<SteerInput> {
        lock(&self.steering.received).clone()
    }

    /* steers are recorded but never delivered */
    pub fn hold_steers(&self, held: bool) {
        self.steering.held.store(held, Ordering::SeqCst);
    }
}
