use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use markhor_contract::warm::{WarmActivity, WarmRelease};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::adapter::Timeouts;
use crate::dialog::{Dialog, classify};
use crate::group::Cleanup;
use crate::stdin::StdinLink;
use crate::warm_pi::LivePi;
use crate::wire::{ABORT_ID, CLEAR_ID, Frame, command_line, dialog_cancel_line, parse_frame};

/* a reader keeps draining while parked */
pub struct ParkedPi {
    resume: oneshot::Sender<()>,
    task: JoinHandle<Left>,
    watch: Arc<Watch>,
    leader: u32,
}

/* a self-started pi run may still be open */
pub struct Resumed {
    pub live: LivePi,
    pub wake_open: bool,
}

enum Left {
    Resumed(Box<Resumed>),
    Ended(Cleanup),
}

#[derive(Default)]
struct Watch {
    exited: AtomicBool,
    busy: AtomicBool,
    last_output: Mutex<Option<Instant>>,
}

impl ParkedPi {
    pub fn park(live: LivePi, timeouts: Timeouts) -> Self {
        let watch = Arc::new(Watch::default());
        let leader = live.group.leader();
        let (resume, asked) = oneshot::channel();
        let task = tokio::spawn(watch_parked(live, asked, watch.clone(), timeouts));

        Self {
            resume,
            task,
            watch,
            leader,
        }
    }

    pub fn leader(&self) -> u32 {
        self.leader
    }

    pub fn alive(&self) -> bool {
        !self.watch.exited.load(Ordering::SeqCst)
    }

    pub fn activity(&mut self) -> WarmActivity {
        let last_output = match self.watch.last_output.lock() {
            Ok(at) => *at,
            Err(poisoned) => *poisoned.into_inner(),
        };

        WarmActivity {
            busy: self.watch.busy.load(Ordering::SeqCst),
            last_output,
        }
    }

    /* None: the reader task is gone */
    pub async fn resume(self) -> Option<Resumed> {
        self.resume.send(()).ok()?;

        match self.task.await {
            Ok(Left::Resumed(resumed)) => Some(*resumed),
            Ok(Left::Ended(_)) | Err(_) => None,
        }
    }

    /* dropping the sender starts the teardown */
    pub fn release(self) -> WarmRelease {
        let Self { resume, task, .. } = self;

        drop(resume);

        Box::pin(async move {
            match task.await {
                Ok(Left::Ended(Cleanup::Reaped) | Left::Resumed(_)) => Ok(()),
                Ok(Left::Ended(Cleanup::Unknown(error))) => Err(error),
                Err(join) => Err(format!("pi teardown failed: {join}")),
            }
        })
    }
}

async fn watch_parked(
    mut live: LivePi,
    mut asked: oneshot::Receiver<()>,
    watch: Arc<Watch>,
    timeouts: Timeouts,
) -> Left {
    let (mut reading, mut watching, mut run_open) = (true, true, false);

    loop {
        tokio::select! {
            resumed = &mut asked => {
                if resumed.is_ok() {
                    return Left::Resumed(Box::new(Resumed { live, wake_open: run_open }));
                }

                return Left::Ended(end_parked(live, run_open, &timeouts).await);
            }
            line = live.lines.next_line(), if reading => match line {
                Ok(Some(line)) => {
                    run_open = observe_parked(&live.stdin, &line, run_open);
                    watch.saw(run_open);
                }
                Ok(None) | Err(_) => {
                    reading = false;
                    watch.exited.store(true, Ordering::SeqCst);
                }
            },
            exit = live.group.leader_exit(), if watching => {
                watching = false;
                watch.exited.store(true, Ordering::SeqCst);

                if exit.is_ok() {
                    live.group.kill();
                }
            }
        }
    }
}

impl Watch {
    fn saw(&self, busy: bool) {
        self.busy.store(busy, Ordering::SeqCst);

        if let Ok(mut at) = self.last_output.lock() {
            *at = Some(Instant::now());
        }
    }
}

/* nobody answers: cancel asks, track pi's run */
fn observe_parked(stdin: &StdinLink, line: &str, run_open: bool) -> bool {
    match parse_frame(line) {
        Ok(Frame::Dialog(body)) => {
            match classify(&body) {
                Dialog::Guard { id, .. } => stdin.send(dialog_cancel_line(&id)),
                Dialog::Ask { pending, .. } => stdin.send(pending.refusal_line()),
                Dialog::Ignore => {}
            }

            run_open
        }
        Ok(Frame::Event { kind, .. }) => match kind.as_str() {
            "agent_start" => true,
            "agent_settled" => false,
            _ => run_open,
        },
        _ => run_open,
    }
}

/* abort pi's own run, then EOF, TERM, KILL */
async fn end_parked(mut live: LivePi, run_open: bool, timeouts: &Timeouts) -> Cleanup {
    if run_open {
        live.stdin.send(command_line(CLEAR_ID, "clear_queue"));
        live.stdin.send(command_line(ABORT_ID, "abort"));
    }

    live.stdin.close();
    live.group.stop(timeouts).await
}
