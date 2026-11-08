use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use markhor_contract::warm::{WarmActivity, WarmRelease};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::adapter::Timeouts;
use crate::codex_live::LiveCodex;
use crate::parked_held::refuse_overflow;
use crate::session::LiveThread;
use crate::turn::stop_process;
use crate::wire::{Message, parse_message, text_at};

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

#[derive(Default)]
struct Background {
    open_items: HashSet<String>,
    held: Vec<String>,
}

impl ParkedCodex {
    pub fn park(live: LiveCodex, thread: LiveThread, timeouts: Timeouts) -> Self {
        let watch = Arc::new(Watch::default());
        let leader = live.child.id();
        let (resume, asked) = oneshot::channel();
        let task = tokio::spawn(watch_parked(live, asked, watch.clone(), timeouts));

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
    watch: Arc<Watch>,
    timeouts: Timeouts,
) -> Option<Resumed> {
    let mut background = Background::default();
    let (mut reading, mut running) = (true, true);

    loop {
        tokio::select! {
            resumed = &mut asked => {
                if resumed.is_ok() {
                    return Some(Resumed { live, held: background.held });
                }

                end_parked(live, &timeouts).await;

                return None;
            }
            line = live.lines.next_line(), if reading => match line {
                Ok(Some(line)) => {
                    if let Some(refusal) = refuse_overflow(&background.held, &line) {
                        live.stdin.send(refusal);

                        continue;
                    }

                    background.observe(&line);
                    watch.saw(background.busy());
                }
                Ok(None) | Err(_) => {
                    reading = false;
                    watch.exited.store(true, Ordering::SeqCst);
                }
            },
            _ = live.child.wait(), if running => {
                running = false;
                watch.exited.store(true, Ordering::SeqCst);
                live.group.kill();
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

impl Background {
    fn busy(&self) -> bool {
        !self.open_items.is_empty() || !self.held.is_empty()
    }

    /* late output of settled turns: tracked, dropped */
    fn observe(&mut self, line: &str) {
        let Ok(Some(message)) = parse_message(line) else {
            return;
        };

        match message {
            Message::ServerRequest { .. } => self.held.push(line.to_owned()),
            Message::Notification { method, params } => {
                let item = match text_at(&params, "/itemId") {
                    "" => text_at(&params, "/item/id"),
                    id => id,
                };

                match method.as_str() {
                    "item/completed" => self.open_items.remove(item),
                    _ if !item.is_empty() => self.open_items.insert(item.to_owned()),
                    _ => false,
                };
            }
            Message::Response { .. } => {}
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
