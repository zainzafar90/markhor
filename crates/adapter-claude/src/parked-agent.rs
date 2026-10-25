use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use zenro_contract::warm::{WarmActivity, WarmRelease};

use crate::adapter::Timeouts;
use crate::agent_process::{Carry, ClaudeProcess, end_parked};
use crate::drive::is_plan_tool;
use crate::wire::{Frame, parse_frame};

/* a reader keeps draining while parked */
pub struct ParkedClaude {
    resume: oneshot::Sender<()>,
    task: JoinHandle<Option<ClaudeProcess>>,
    watch: Arc<Watch>,
    leader: Option<u32>,
}

#[derive(Default)]
struct Watch {
    exited: AtomicBool,
    /* its live mode no longer matches launch */
    drifted: AtomicBool,
    busy: AtomicBool,
    last_output: Mutex<Option<Instant>>,
}

impl ParkedClaude {
    pub fn park(process: ClaudeProcess, timeouts: Timeouts) -> Self {
        let watch = Arc::new(Watch::default());
        let leader = process.child.id();
        let (resume, asked) = oneshot::channel();

        watch.busy.store(process.carry.busy(), Ordering::SeqCst);

        let task = tokio::spawn(watch_parked(process, asked, watch.clone(), timeouts));

        Self {
            resume,
            task,
            watch,
            leader,
        }
    }

    pub fn leader(&self) -> Option<u32> {
        self.leader
    }

    /* a drifted process is never reused */
    pub fn alive(&mut self) -> bool {
        !self.watch.exited.load(Ordering::SeqCst) && !self.watch.drifted.load(Ordering::SeqCst)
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
    watch: Arc<Watch>,
    timeouts: Timeouts,
) -> Option<ClaudeProcess> {
    let (mut reading, mut running) = (true, true);

    loop {
        tokio::select! {
            resumed = &mut asked => {
                if resumed.is_ok() {
                    return Some(process);
                }

                end_parked(process, &timeouts).await;

                return None;
            }
            line = process.stdout.next_line(), if reading => match line {
                Ok(Some(line)) => {
                    tracing::info_span!("parked_claude", pid = ?process.child.id())
                        .in_scope(|| observe_parked(&mut process.carry, &line));
                    watch.saw(&process.carry);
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
        self.drifted.store(carry.plan_drifted, Ordering::SeqCst);

        if let Ok(mut at) = self.last_output.lock() {
            *at = Some(Instant::now());
        }
    }
}

/* lifecycle and background tasks, any time */
pub fn track(carry: &mut Carry, frame: &Frame) {
    match frame {
        Frame::Lifecycle(_) => carry.reports_lifecycle = true,
        Frame::System(system) if system.subtype == "background_tasks_changed" => {
            carry.background_tasks = system.tasks.as_ref().map_or(0, Vec::len);
        }
        _ => {}
    }
}

/* nobody listens: remember turns and asks */
fn observe_parked(carry: &mut Carry, line: &str) {
    let Ok(frame) = parse_frame(line) else {
        return;
    };

    track(carry, &frame);

    match frame {
        Frame::ControlRequest(_) => carry.held.push(line.to_owned()),
        Frame::Result(_) => carry.wake_open = false,
        Frame::System(system) if system.subtype == "init" => carry.wake_open = true,
        Frame::Assistant(message) => {
            let blocks = message.message.blocks();
            let kinds: Vec<&str> = blocks.iter().map(|block| block.kind.as_str()).collect();
            let tools: Vec<&str> = blocks
                .iter()
                .filter(|block| block.kind == "tool_use")
                .map(|block| block.name.as_str())
                .collect();

            /* ids only; content may hold secrets */
            tracing::info!(uuid = ?message.uuid, message_id = ?message.message.id, ?kinds,
                ?tools, "claude output while parked is not shown");
            carry.wake_open = true;
            carry.plan_drifted |= tools.iter().any(|name| is_plan_tool(name));
        }
        Frame::User(message) => {
            let results: Vec<String> = message
                .message
                .blocks()
                .into_iter()
                .filter(|block| block.kind == "tool_result")
                .map(|block| block.tool_use_id)
                .collect();

            if !results.is_empty() {
                tracing::info!(?results, "claude tool results while parked are not shown");
            }

            carry.wake_open = true;
        }
        Frame::StreamEvent(_) => carry.wake_open = true,
        _ => {}
    }
}

#[cfg(test)]
#[path = "parked-output-tests.rs"]
mod tests;
