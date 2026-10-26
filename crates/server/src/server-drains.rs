use std::future::Future;
use std::time::Duration;

use futures::future::BoxFuture;
use tokio::task::{AbortHandle, JoinHandle};

enum Step {
    Abort(AbortHandle),
    Drain {
        name: &'static str,
        limit: Duration,
        run: BoxFuture<'static, ()>,
    },
}

/* shutdown steps, run in the order they were added */
#[derive(Default)]
pub struct Drains {
    steps: Vec<Step>,
}

impl Drains {
    pub fn abort<T>(mut self, task: &JoinHandle<T>) -> Self {
        self.steps.push(Step::Abort(task.abort_handle()));

        self
    }

    /* the name is logged when the future outlives the limit */
    pub fn drain(
        mut self,
        name: &'static str,
        limit: Duration,
        run: impl Future<Output = ()> + Send + 'static,
    ) -> Self {
        self.steps.push(Step::Drain {
            name,
            limit,
            run: Box::pin(run),
        });

        self
    }

    /* a task that ends abnormally is logged too */
    pub fn drain_task<T: Send + 'static>(
        self,
        name: &'static str,
        limit: Duration,
        task: JoinHandle<T>,
    ) -> Self {
        self.drain(name, limit, async move {
            if task.await.is_err() {
                tracing::warn!(drain = name, "ended abnormally");
            }
        })
    }

    pub async fn run(self) {
        for step in self.steps {
            match step {
                Step::Abort(handle) => handle.abort(),
                Step::Drain { name, limit, run } => {
                    if tokio::time::timeout(limit, run).await.is_err() {
                        tracing::warn!(drain = name, "did not stop in time");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    fn record(
        log: &Arc<Mutex<Vec<&'static str>>>,
        name: &'static str,
    ) -> impl Future<Output = ()> + 'static {
        let log = log.clone();

        async move {
            if let Ok(mut seen) = log.lock() {
                seen.push(name);
            }
        }
    }

    #[tokio::test]
    async fn steps_run_in_the_order_they_were_added() {
        let log = Arc::new(Mutex::new(Vec::new()));

        Drains::default()
            .drain("a", Duration::from_secs(1), record(&log, "a"))
            .drain("b", Duration::from_secs(1), record(&log, "b"))
            .run()
            .await;

        assert_eq!(*log.lock().unwrap(), ["a", "b"]);
    }

    #[tokio::test]
    async fn a_slow_step_is_cut_at_its_limit_and_the_next_still_runs() {
        let log = Arc::new(Mutex::new(Vec::new()));

        Drains::default()
            .drain("slow", Duration::from_millis(20), std::future::pending())
            .drain("next", Duration::from_secs(1), record(&log, "next"))
            .run()
            .await;

        assert_eq!(*log.lock().unwrap(), ["next"]);
    }

    #[tokio::test]
    async fn an_abort_step_stops_the_task() {
        let task = tokio::spawn(std::future::pending::<()>());

        Drains::default().abort(&task).run().await;

        assert!(task.await.unwrap_err().is_cancelled());
    }
}
