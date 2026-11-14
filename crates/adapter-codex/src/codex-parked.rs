use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use markhor_contract::warm::{WarmActivity, WarmRelease};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::adapter::Timeouts;
use crate::codex_live::LiveCodex;
use crate::group::stop_process;
use crate::notes_slot::ChatNotes;
use crate::parked_background::Background;
use crate::parked_held::refuse_overflow;
use crate::session::LiveThread;

/* a reader keeps draining while parked */
pub struct ParkedCodex {
    resume: oneshot::Sender<()>,
    task: JoinHandle<Option<Resumed>>,
    watch: Arc<Watch>,
    leader: Option<u32>,
    pub thread: LiveThread,
}

/* server requests read while parked come back */
pub struct Resumed {
    pub live: LiveCodex,
    pub held: Vec<String>,
}

#[derive(Default)]
struct Watch {
    exited: AtomicBool,
    busy: AtomicBool,
    last_output: Mutex<Option<Instant>>,
}

impl ParkedCodex {
    pub fn park(live: LiveCodex, thread: LiveThread, timeouts: Timeouts, notes: ChatNotes) -> Self {
        let watch = Arc::new(Watch::default());
        let leader = live.child.id();
        let (resume, asked) = oneshot::channel();
        let task = tokio::spawn(watch_parked(live, asked, (watch.clone(), notes), timeouts));

        Self {
            resume,
            task,
            watch,
            leader,
            thread,
        }
    }

    pub fn leader(&self) -> Option<u32> {
        self.leader
    }

    pub fn alive(&mut self) -> bool {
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

    pub async fn resume(self) -> Option<Resumed> {
        self.resume.send(()).ok()?;

        self.task.await.ok().flatten()
    }

    /* dropping the sender starts the teardown */
    pub fn release(self) -> WarmRelease {
        let Self { resume, task, .. } = self;

        drop(resume);

        Box::pin(async move {
            task.await
                .map(drop)
                .map_err(|join| format!("codex teardown failed: {join}"))
        })
    }
}

async fn watch_parked(
    mut live: LiveCodex,
    mut asked: oneshot::Receiver<()>,
    (watch, notes): (Arc<Watch>, ChatNotes),
    timeouts: Timeouts,
) -> Option<Resumed> {
    let mut background = Background::default();
    let (mut reading, mut running) = (true, true);
    /* a refusal waits for room; stdout pauses */
    let mut refusal: Option<String> = None;

    loop {
        let waiting = refusal.as_ref().map_or(0, |line| line.len() + 1);

        tokio::select! {
            resumed = &mut asked => {
                notes.tasks(Vec::new()).await;

                if resumed.is_ok() {
                    return Some(Resumed { live, held: background.held });
                }

                end_parked(live, &timeouts).await;

                return None;
            }
            () = live.stdin.room(waiting), if refusal.is_some() => {
                if let Some(line) = refusal.take() {
                    live.stdin.send(line);
                }
            }
            line = live.lines.next_line(), if reading && refusal.is_none() => match line {
                Ok(Some(line)) => {
                    refusal = refuse_overflow(&background.held, &line);

                    if refusal.is_some() {
                        continue;
                    }

                    let changed = background.observe(&line);

                    watch.saw(background.busy());

                    if changed {
                        notes.tasks(background.commands().to_vec()).await;
                    }
                }
                Ok(None) | Err(_) => {
                    reading = false;
                    watch.exited.store(true, Ordering::SeqCst);
                    notes.tasks(Vec::new()).await;
                }
            },
            _ = live.child.wait(), if running => {
                running = false;
                watch.exited.store(true, Ordering::SeqCst);
                live.group.kill();
                notes.tasks(Vec::new()).await;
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

/* stdin EOF asks app-server to exit */
async fn end_parked(live: LiveCodex, timeouts: &Timeouts) {
    let LiveCodex {
        mut child,
        group,
        mut stdin,
        ..
    } = live;

    stdin.close();
    stop_process(&mut child, group, timeouts).await;
}
