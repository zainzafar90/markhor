use std::time::Duration;

use crate::server_start::RunningServer;

const RUN_DRAIN_TIMEOUT: Duration = Duration::from_secs(10);
const HTTP_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);
const WARM_DRAIN_TIMEOUT: Duration = Duration::from_secs(15);
const SCRIPT_DRAIN_TIMEOUT: Duration = Duration::from_secs(30);
const TERMINAL_DRAIN_TIMEOUT: Duration = Duration::from_secs(20);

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

        if tokio::time::timeout(HTTP_DRAIN_TIMEOUT, self.serve)
            .await
            .is_err()
        {
            tracing::warn!("http connections did not drain in time");
        }

        if tokio::time::timeout(HTTP_DRAIN_TIMEOUT, self.agent_tools)
            .await
            .is_err()
        {
            tracing::warn!("agent tool connections did not drain in time");
        }

        self.scheduler.abort();
        self.reconcile.abort();
        self.worktrees.abort();

        if tokio::time::timeout(SCRIPT_DRAIN_TIMEOUT, self.scripts.drain())
            .await
            .is_err()
        {
            tracing::warn!("scripts did not stop in time; parent-death cleanup remains armed");
        }

        if tokio::time::timeout(TERMINAL_DRAIN_TIMEOUT, self.terminals.drain())
            .await
            .is_err()
        {
            tracing::warn!("terminals did not stop in time; boot sweeps their groups");
        }

        if self.reaper.await.is_err() {
            tracing::warn!("warm reaper ended abnormally");
        }

        if tokio::time::timeout(WARM_DRAIN_TIMEOUT, self.warm.drain())
            .await
            .is_err()
        {
            tracing::warn!("warm agents did not stop in time; boot will stop them");
        }
    }
}
