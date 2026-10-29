use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::watch;

use crate::fake_clock::ClockSkew;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Point {
    BeforeClaim,
    BeforeClaimAdmission,
    AfterClaimAdmission,
    AfterClaim,
    AfterCeilingCheck,
    MidStream,
    AfterEnded,
    AfterWorktreeAdd,
    AfterWorktreeRemove,
    BeforeWorktreeMove,
    AfterSessionRead,
    MidRestore,
    AfterRestore,
    AfterUndoHold,
    AfterUndoCheck,
    AfterPatchSeal,
    AfterScheduleClaim,
    AfterTransferBegin,
}

struct Gate {
    reached: watch::Sender<bool>,
    released: watch::Sender<bool>,
}

/* armed point holds its first reacher */
#[derive(Default)]
pub struct Barriers {
    gates: Mutex<HashMap<Point, Arc<Gate>>>,
    /* unarmed reach skips the lock */
    armed: AtomicBool,
    clock: ClockSkew,
}

impl Barriers {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn clock(&self) -> &ClockSkew {
        &self.clock
    }

    pub fn arm(&self, point: Point) {
        let gate = Arc::new(Gate {
            reached: watch::channel(false).0,
            released: watch::channel(false).0,
        });

        self.with_gates(|gates| {
            gates.insert(point, gate);
        });
        self.armed.store(true, Ordering::Release);
    }

    pub async fn reach(&self, point: Point) {
        let Some(gate) = self.gate(point) else {
            return;
        };

        let first = gate
            .reached
            .send_if_modified(|reached| !std::mem::replace(reached, true));

        if !first {
            return;
        }

        let mut released = gate.released.subscribe();

        while !*released.borrow_and_update() {
            if released.changed().await.is_err() {
                return;
            }
        }
    }

    pub async fn wait_reached(&self, point: Point) {
        let Some(gate) = self.gate(point) else {
            return;
        };

        let mut reached = gate.reached.subscribe();

        while !*reached.borrow_and_update() {
            if reached.changed().await.is_err() {
                return;
            }
        }
    }

    pub fn release(&self, point: Point) {
        if let Some(gate) = self.gate(point) {
            gate.released.send_replace(true);
        }
    }

    fn gate(&self, point: Point) -> Option<Arc<Gate>> {
        if !self.armed.load(Ordering::Acquire) {
            return None;
        }

        self.with_gates(|gates| gates.get(&point).cloned())
    }

    fn with_gates<T>(&self, apply: impl FnOnce(&mut HashMap<Point, Arc<Gate>>) -> T) -> T {
        let mut gates = match self.gates.lock() {
            Ok(gates) => gates,
            Err(poisoned) => poisoned.into_inner(),
        };

        apply(&mut gates)
    }
}
