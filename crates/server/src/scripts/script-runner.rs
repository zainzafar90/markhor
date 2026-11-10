use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use markhor_contract::ids::ScriptRunId;
use markhor_contract::project_env::ProjectEnv;
use tokio::sync::watch;

use crate::op_error::OpError;
use crate::scripts::output::OutputTail;
use crate::scripts::process::{Ending, ScriptJob, spawn_script, status_of};
use crate::scripts::run_row::{Finish, finish_run};
use crate::secrets::project_env::project_env;
use crate::store::handle::Store;

/* live runs only; the database holds every state */
#[derive(Clone)]
pub struct ScriptRunner {
    pub(super) store: Store,
    pub(super) shutdown: watch::Receiver<bool>,
    stops: Arc<Mutex<HashMap<ScriptRunId, watch::Sender<bool>>>>,
    tasks: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
}

impl ScriptRunner {
    pub fn new(store: Store, shutdown: watch::Receiver<bool>) -> Self {
        Self {
            store,
            shutdown,
            stops: Arc::default(),
            tasks: Arc::default(),
        }
    }

    /* the row is already stored as running */
    pub fn launch(&self, job: ScriptJob) {
        let (stop, stopped) = watch::channel(false);

        if let Ok(mut stops) = self.stops.lock() {
            stops.insert(job.run_id, stop);
        }

        let mut tasks = self.tasks.lock().unwrap_or_else(|error| error.into_inner());

        tasks.retain(|task| !task.is_finished());
        tasks.push(tokio::spawn(self.clone().run(job, stopped)));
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

    pub async fn drain(&self) {
        loop {
            let tasks = {
                let mut tasks = self.tasks.lock().unwrap_or_else(|error| error.into_inner());

                std::mem::take(&mut *tasks)
            };

            if tasks.is_empty() {
                return;
            }

            for task in tasks {
                if let Err(error) = task.await {
                    tracing::error!(%error, "script task failed during shutdown");
                }
            }
        }
    }

    async fn start(
        &self,
        job: &ScriptJob,
        tail: &mut OutputTail,
        stopped: watch::Receiver<bool>,
    ) -> Ending {
        match spawn_script(job) {
            Ok(child) => self.watch(job, child, tail, stopped).await,
            Err(problem) => {
                tail.note(&problem);
                Ending::NotStarted
            }
        }
    }

    fn halted(&self, stopped: &watch::Receiver<bool>) -> bool {
        *stopped.borrow() || *self.shutdown.borrow()
    }

    async fn run(self, mut job: ScriptJob, stopped: watch::Receiver<bool>) {
        let run_id = job.run_id;
        let mut tail = OutputTail::default();
        let begun = Instant::now();
        let found = match self.halted(&stopped) {
            true => Err(Ending::Stopped),
            false => {
                let lookup = project_env(&job.project_root);

                lookup_env(lookup, stopped.clone(), self.shutdown.clone(), job.timeout).await
            }
        };

        let ending = match found {
            Err(ending) => ending,
            Ok(Err(error)) => {
                tail.note(&error.to_string());
                Ending::NotStarted
            }
            Ok(Ok(env)) => {
                tail.hide(env.hidden());
                job.env = env;
                job.timeout = job.timeout.saturating_sub(begun.elapsed());

                match self.halted(&stopped) {
                    true => Ending::Stopped,
                    false => self.start(&job, &mut tail, stopped).await,
                }
            }
        };

        tail.finish();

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
}

/* stop, shutdown or deadline end a slow lookup */
pub(super) async fn lookup_env(
    lookup: impl Future<Output = Result<ProjectEnv, OpError>>,
    mut stopped: watch::Receiver<bool>,
    mut shutdown: watch::Receiver<bool>,
    timeout: Duration,
) -> Result<Result<ProjectEnv, OpError>, Ending> {
    tokio::select! {
        biased;
        Ok(_) = stopped.wait_for(|stop| *stop) => Err(Ending::Stopped),
        Ok(_) = shutdown.wait_for(|stop| *stop) => Err(Ending::Stopped),
        () = tokio::time::sleep(timeout) => Err(Ending::TimedOut),
        env = lookup => Ok(env),
    }
}

#[cfg(test)]
#[path = "script-lookup-tests.rs"]
mod lookup_tests;
