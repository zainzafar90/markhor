use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use markhor_contract::ids::ScriptRunId;
use tokio::sync::watch;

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

    async fn run(self, mut job: ScriptJob, stopped: watch::Receiver<bool>) {
        let run_id = job.run_id;
        let mut tail = OutputTail::default();

        let ending = if *self.shutdown.borrow() {
            Ending::Stopped
        } else {
            match project_env(&job.project_root).await {
                Ok(env) => {
                    tail.hide(env.hidden());
                    job.env = env;
                    self.start(&job, &mut tail, stopped).await
                }
                Err(error) => {
                    tail.note(&error.to_string());
                    Ending::NotStarted
                }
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
}
