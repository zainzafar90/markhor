use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Child;
use tokio::sync::watch;
use zenro_contract::ids::ScriptRunId;

use crate::process::marker::read_start_marker;
use crate::scripts::output::OutputTail;
use crate::scripts::process::{
    Ending, ScriptJob, drain, end_group, spawn_script, status_of, terminate,
};
use crate::scripts::run_row::{Finish, finish_run, record_group, save_output};
use crate::store::handle::Store;

const SAVE_EVERY: Duration = Duration::from_millis(500);

/* live runs only; the database holds every state */
#[derive(Clone)]
pub struct ScriptRunner {
    store: Store,
    shutdown: watch::Receiver<bool>,
    stops: Arc<Mutex<HashMap<ScriptRunId, watch::Sender<bool>>>>,
}

impl ScriptRunner {
    pub fn new(store: Store, shutdown: watch::Receiver<bool>) -> Self {
        Self {
            store,
            shutdown,
            stops: Arc::default(),
        }
    }

    /* the row is already stored as running */
    pub fn launch(&self, job: ScriptJob) {
        let (stop, stopped) = watch::channel(false);

        if let Ok(mut stops) = self.stops.lock() {
            stops.insert(job.run_id, stop);
        }

        tokio::spawn(self.clone().run(job, stopped));
    }

    /* false: not live in this server */
    pub fn stop(&self, run_id: ScriptRunId) -> bool {
        let Ok(stops) = self.stops.lock() else {
            return false;
        };

        stops
            .get(&run_id)
            .is_some_and(|stop| stop.send(true).is_ok())
    }

    async fn run(self, job: ScriptJob, stopped: watch::Receiver<bool>) {
        let run_id = job.run_id;
        let mut tail = OutputTail::default();
        let ending = match spawn_script(&job) {
            Ok(child) => self.watch(&job, child, &mut tail, stopped).await,
            Err(problem) => {
                tail.note(&problem);
                Ending::NotStarted
            }
        };
        let (status, exit_code) = status_of(ending);
        let output = tail.text();
        let truncated = tail.truncated();
        let saved = self
            .store
            .write(move |tx| {
                let end = Finish {
                    status,
                    exit_code,
                    output: &output,
                    truncated,
                };

                finish_run(tx, run_id, &end)
            })
            .await;

        if let Ok(mut stops) = self.stops.lock() {
            stops.remove(&run_id);
        }

        match saved {
            Ok(_) => tracing::info!(%run_id, status = status.as_str(), ?exit_code, "script ended"),
            Err(error) => tracing::error!(%run_id, %error, "script end not saved; boot marks it"),
        }
    }

    async fn watch(
        &self,
        job: &ScriptJob,
        mut child: Child,
        tail: &mut OutputTail,
        mut stopped: watch::Receiver<bool>,
    ) -> Ending {
        let group = child.id();
        let Some(mut stdout) = child.stdout.take() else {
            tail.note("the script has no output pipe");
            return Ending::Exited(terminate(&mut child, group).await);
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
                    end_group(group);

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

        terminate(&mut child, group).await;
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
