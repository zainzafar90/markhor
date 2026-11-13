use std::time::Duration;

use tokio::task::JoinHandle;

use crate::agent_cli::state::AgentCli;
use crate::project::clone_slots::CloneSlots;
use crate::scripts::runner::ScriptRunner;
use crate::server_drains::Drains;
use crate::server_start::RunningServer;
use crate::terminal::registry::Terminals;
use crate::warm::chats::WarmChats;
use std::sync::Arc;

const RUN_DRAIN_TIMEOUT: Duration = Duration::from_secs(10);
const HTTP_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);
const WARM_DRAIN_TIMEOUT: Duration = Duration::from_secs(15);
const SCRIPT_DRAIN_TIMEOUT: Duration = Duration::from_secs(30);
const TERMINAL_DRAIN_TIMEOUT: Duration = Duration::from_secs(20);
const CLONE_DRAIN_TIMEOUT: Duration = Duration::from_secs(10);
const UPDATE_DRAIN_TIMEOUT: Duration = Duration::from_secs(20);

/* every task shutdown waits for or stops */
pub struct ServerTasks {
    pub serve: JoinHandle<std::io::Result<()>>,
    pub agent_tools: JoinHandle<std::io::Result<()>>,
    pub schedule_loop: JoinHandle<()>,
    pub scheduler: JoinHandle<()>,
    pub reconcile: JoinHandle<()>,
    pub worktrees: JoinHandle<()>,
    pub scripts: ScriptRunner,
    pub terminals: Terminals,
    pub reaper: JoinHandle<()>,
    pub warm: Arc<WarmChats>,
    pub agent_cli: Arc<AgentCli>,
    pub clones: CloneSlots,
}

pub fn shutdown_drains(tasks: ServerTasks) -> Drains {
    let (scripts, terminals, warm) = (tasks.scripts, tasks.terminals, tasks.warm);
    let (agent_cli, clones) = (tasks.agent_cli, tasks.clones);

    Drains::default()
        .drain(
            "clones; their folders are removed",
            CLONE_DRAIN_TIMEOUT,
            async move { clones.stop().await },
        )
        .drain_task("http connections", HTTP_DRAIN_TIMEOUT, tasks.serve)
        .drain_task(
            "agent tool connections",
            HTTP_DRAIN_TIMEOUT,
            tasks.agent_tools,
        )
        .drain_task("schedule loop", HTTP_DRAIN_TIMEOUT, tasks.schedule_loop)
        .abort(&tasks.scheduler)
        .abort(&tasks.reconcile)
        .abort(&tasks.worktrees)
        .drain(
            "scripts; parent-death cleanup remains armed",
            SCRIPT_DRAIN_TIMEOUT,
            async move { scripts.drain().await },
        )
        .drain(
            "terminals; boot sweeps their groups",
            TERMINAL_DRAIN_TIMEOUT,
            async move { terminals.drain().await },
        )
        .drain(
            "agent updates; boot sweeps survivors",
            UPDATE_DRAIN_TIMEOUT,
            async move { agent_cli.stop_updates().await },
        )
        .drain_task("warm reaper", WARM_DRAIN_TIMEOUT, tasks.reaper)
        .drain(
            "warm agents; boot will stop them",
            WARM_DRAIN_TIMEOUT,
            async move { warm.drain().await },
        )
}

impl RunningServer {
    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn open_url(&self) -> String {
        format!("http://{}/#token={}", self.addr, self.token)
    }

    pub async fn shutdown(self) {
        self.shutdown.send_replace(true);
        self.warm.close();

        let interrupted = self.active_runs.interrupt_all();

        tracing::info!(interrupted, "shutting down");

        let drained = tokio::time::timeout(RUN_DRAIN_TIMEOUT, async {
            while self.active_runs.count() > 0 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;

        if drained.is_err() {
            tracing::warn!(
                left = self.active_runs.count(),
                "runs still active at shutdown; boot recovery will mark them"
            );
        }

        self.drains.run().await;
    }
}
