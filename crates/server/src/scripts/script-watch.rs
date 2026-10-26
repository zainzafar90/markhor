use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Child;
use tokio::sync::watch;
use zenro_contract::ids::ScriptRunId;

use crate::process::marker::read_start_marker;
use crate::process::stop::end_group;
use crate::scripts::output::OutputTail;
use crate::scripts::process::{Ending, ScriptJob, drain, terminate};
use crate::scripts::run_row::{record_group, save_output};
use crate::scripts::runner::ScriptRunner;

const SAVE_EVERY: Duration = Duration::from_millis(500);

impl ScriptRunner {
    pub(super) async fn watch(
        &self,
        job: &ScriptJob,
        mut child: Child,
        tail: &mut OutputTail,
        mut stopped: watch::Receiver<bool>,
    ) -> Ending {
        let group = child.id();
        /* dropping stdin kills the script group */
        let _ownership = child.stdin.take();
        let Some(mut stdout) = child.stdout.take() else {
            tail.note("the script has no output pipe");
            return match terminate(&mut child, group).await {
                Ok(code) => Ending::Exited(code),
                Err(error) => {
                    tail.note(&error);

                    Ending::CleanupUnknown
                }
            };
        };

        self.remember_group(job.run_id, group).await;

        let mut shutdown = self.shutdown.clone();
        let mut buffer = vec![0; 8192];
        let mut open = true;
        let mut save = tokio::time::interval(SAVE_EVERY);
        let deadline = tokio::time::sleep(job.timeout);
        /* resolves once; a dropped sender never resolves */
        let closing = async move {
            if shutdown.wait_for(|stop| *stop).await.is_err() {
                std::future::pending::<()>().await;
            }
        };

        tokio::pin!(deadline, closing);

        let ending = loop {
            tokio::select! {
                read = stdout.read(&mut buffer), if open => match read {
                    Ok(0) | Err(_) => open = false,
                    Ok(count) => tail.push(&buffer[..count]),
                },
                status = child.wait() => {
                    drain(&mut stdout, tail).await;
                    if let Err(error) = end_group(group).await {
                        tail.note(&error);

                        break Ending::CleanupUnknown;
                    }

                    break Ending::Exited(status.ok().and_then(|status| status.code()));
                }
                () = &mut deadline => break Ending::TimedOut,
                Ok(()) = stopped.changed() => break Ending::Stopped,
                () = &mut closing => break Ending::Stopped,
                _ = save.tick() => self.save(job.run_id, tail).await,
            }
        };

        if ending != Ending::TimedOut && ending != Ending::Stopped {
            return ending;
        }

        if let Err(error) = terminate(&mut child, group).await {
            tail.note(&error);

            return Ending::CleanupUnknown;
        }
        drain(&mut stdout, tail).await;

        ending
    }

    async fn save(&self, run_id: ScriptRunId, tail: &mut OutputTail) {
        if !tail.take_changed() {
            return;
        }

        let output = tail.text();
        let truncated = tail.truncated();

        if let Err(error) = self
            .store
            .write(move |tx| save_output(tx, run_id, &output, truncated))
            .await
        {
            tracing::warn!(%run_id, %error, "script output not saved yet");
        }
    }

    /* a failure only loses crash cleanup */
    async fn remember_group(&self, run_id: ScriptRunId, group: Option<u32>) {
        let Some(group) = group else {
            return;
        };
        let marker = tokio::task::spawn_blocking(move || read_start_marker(group)).await;
        let Ok(Ok(Some(marker))) = marker else {
            tracing::warn!(%run_id, group, "script group marker unreadable");
            return;
        };

        if let Err(error) = self
            .store
            .write(move |tx| record_group(tx, run_id, group, &marker))
            .await
        {
            tracing::warn!(%run_id, %error, "script group not recorded");
        }
    }
}
