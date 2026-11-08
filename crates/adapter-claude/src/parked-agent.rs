use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use markhor_contract::ids::{NativeSessionId, RunId};
use markhor_contract::warm::{WarmActivity, WarmRelease};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::adapter::Timeouts;
use crate::agent_process::{Carry, ClaudeProcess, end_parked};
use crate::parked_held::refuse_overflow;
use crate::parked_observe::{WakeReplies, observe_parked};

/* a reader keeps draining while parked */
pub struct ParkedClaude {
    resume: oneshot::Sender<()>,
    task: JoinHandle<Option<ClaudeProcess>>,
    watch: Arc<Watch>,
    leader: Option<u32>,
    session: NativeSessionId,
    /* run whose token the process was spawned with */
    credential: Option<RunId>,
}

#[derive(Default)]
struct Watch {
    exited: AtomicBool,
    busy: AtomicBool,
    last_output: Mutex<Option<Instant>>,
}

impl ParkedClaude {
    pub fn park(
        process: ClaudeProcess,
        (session, credential): (NativeSessionId, Option<RunId>),
        timeouts: Timeouts,
        replies: WakeReplies,
    ) -> Self {
        let watch = Arc::new(Watch::default());
        let leader = process.child.id();
        let (resume, asked) = oneshot::channel();

        watch.busy.store(process.carry.busy(), Ordering::SeqCst);

        let task = tokio::spawn(watch_parked(
            process,
            asked,
            (watch.clone(), replies),
            timeouts,
        ));

        Self {
            resume,
            task,
            watch,
            leader,
            session,
            credential,
        }
    }

    /* only a resumed turn of its session continues */
    pub fn holds(&self, session: &NativeSessionId, resume: bool) -> bool {
        resume && self.session == *session
    }

    /* run tokens die with their run; the next turn has a new one */
    pub fn credentialed(&self) -> bool {
        self.credential.is_some()
    }

    pub fn leader(&self) -> Option<u32> {
        self.leader
    }

    /* mode drift does not end background ownership */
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

    /* None: the reader task is gone */
    pub async fn resume(self) -> Option<ClaudeProcess> {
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
                .map_err(|join| format!("claude teardown failed: {join}"))
        })
    }
}

async fn watch_parked(
    mut process: ClaudeProcess,
    mut asked: oneshot::Receiver<()>,
    (watch, replies): (Arc<Watch>, WakeReplies),
    timeouts: Timeouts,
) -> Option<ClaudeProcess> {
    let (mut reading, mut running) = (true, true);
    /* a denial waits for room; stdout is not read meanwhile */
    let mut denial: Option<String> = None;

    loop {
        let waiting = denial.as_ref().map_or(0, |line| line.len() + 1);

        tokio::select! {
            resumed = &mut asked => {
                if resumed.is_ok() {
                    return Some(process);
                }

                end_parked(process, &timeouts).await;

                return None;
            }
            () = process.stdin.room(waiting), if denial.is_some() => {
                if let Some(line) = denial.take() {
                    process.stdin.send(line);
                }
            }
            line = process.stdout.next_line(), if reading && denial.is_none() => match line {
                Ok(Some(line)) => {
                    denial = refuse_overflow(&process.carry, &line);

                    if denial.is_some() {
                        continue;
                    }

                    let reply = tracing::info_span!("parked_claude", pid = ?process.child.id())
                        .in_scope(|| observe_parked(&mut process.carry, &line));

                    watch.saw(&process.carry);
                    replies.send(reply).await;
                }
                Ok(None) | Err(_) => {
                    reading = false;
                    watch.exited.store(true, Ordering::SeqCst);
                }
            },
            _ = process.child.wait(), if running => {
                running = false;
                watch.exited.store(true, Ordering::SeqCst);
                process.group.kill();
            }
        }
    }
}

impl Watch {
    fn saw(&self, carry: &Carry) {
        self.busy.store(carry.busy(), Ordering::SeqCst);

        if let Ok(mut at) = self.last_output.lock() {
            *at = Some(Instant::now());
        }
    }
}
