use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use markhor_contract::ids::Seq;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use tokio::sync::{Semaphore, watch};

use crate::background::settings_store::read_switches;
use crate::background::tasks::BackgroundTasks;
use crate::journal::read::journal_head;
use crate::notes::parked_masks::ParkedMasks;
use crate::notes::parked_pending::ParkedPending;
use crate::op_error::OpError;
use crate::run::live_output::LiveOutputs;
use crate::schedule::changes::{journal_schedule_change, watch_schedule};
use crate::store::open::{EnvironmentMeta, open_writer, validate_existing};
use crate::timeline::turn_cache::TurnCache;
use crate::timeline::turn_changes::{take_turn_changes, watch_turns};

const OP_TIMEOUT: Duration = Duration::from_secs(10);
const READER_POOL_SIZE: usize = 4;

#[path = "store-read.rs"]
mod read;

/* one writer; acknowledged only after COMMIT */
#[derive(Clone)]
pub struct Store {
    writer: Arc<Mutex<Connection>>,
    readers: Arc<Mutex<Vec<Connection>>>,
    read_slots: Arc<Semaphore>,
    head: Arc<watch::Sender<Seq>>,
    turns: Arc<TurnCache>,
    live: Arc<LiveOutputs>,
    parked: Arc<ParkedPending>,
    masks: Arc<ParkedMasks>,
    background: Arc<BackgroundTasks>,
    path: PathBuf,
    meta: EnvironmentMeta,
}

impl Store {
    pub async fn open(path: &Path) -> Result<Self, OpError> {
        let path = path.to_path_buf();

        run_blocking(move || {
            validate_existing(&path)?;

            let (writer, meta) = open_writer(&path)?;
            let head = journal_head(&writer)?;

            watch_turns(&writer)?;
            watch_schedule(&writer)?;

            let switches = read_switches(&writer)?;

            Ok(Self {
                writer: Arc::new(Mutex::new(writer)),
                readers: Arc::new(Mutex::new(Vec::new())),
                read_slots: Arc::new(Semaphore::new(READER_POOL_SIZE)),
                head: Arc::new(watch::channel(head).0),
                turns: Arc::new(TurnCache::default()),
                live: Arc::new(LiveOutputs::default()),
                parked: Arc::new(ParkedPending::default()),
                masks: Arc::new(ParkedMasks::default()),
                background: Arc::new(BackgroundTasks::new(switches)),
                path,
                meta,
            })
        })
        .await
    }

    pub fn meta(&self) -> EnvironmentMeta {
        self.meta
    }

    pub fn turn_cache(&self) -> &TurnCache {
        &self.turns
    }

    pub fn live_outputs(&self) -> &LiveOutputs {
        &self.live
    }

    pub fn parked_pending(&self) -> Arc<ParkedPending> {
        self.parked.clone()
    }

    pub fn parked_masks(&self) -> &ParkedMasks {
        &self.masks
    }

    pub fn background_tasks(&self) -> Arc<BackgroundTasks> {
        self.background.clone()
    }

    pub fn subscribe_head(&self) -> watch::Receiver<Seq> {
        self.head.subscribe()
    }

    pub async fn write<T, F>(&self, op: F) -> Result<T, OpError>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> Result<T, OpError> + Send + 'static,
    {
        self.write_then(op, |_| ()).await
    }

    /* after_commit runs even if the caller is dropped */
    pub async fn write_then<T, F, A>(&self, op: F, after_commit: A) -> Result<T, OpError>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> Result<T, OpError> + Send + 'static,
        A: FnOnce(&T) + Send + 'static,
    {
        let writer = self.writer.clone();
        let head = self.head.clone();
        let turns = self.turns.clone();
        let meta = self.meta;

        run_blocking(move || {
            let mut conn = lock_store(&writer)?;
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = op(&tx)?;

            journal_schedule_change(&tx, meta)?;

            let seq = journal_head(&tx)?;
            let changes = take_turn_changes(&tx)?;

            tx.commit()?;
            turns.apply(&changes);

            head.send_if_modified(|current| advance(current, seq));
            after_commit(&value);

            Ok(value)
        })
        .await
    }

    pub async fn read<T, F>(&self, op: F) -> Result<T, OpError>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, OpError> + Send + 'static,
    {
        read::read(self, op).await
    }
}

fn advance(current: &mut Seq, seq: Seq) -> bool {
    if seq <= *current {
        return false;
    }

    *current = seq;

    true
}

fn lock_store<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, OpError> {
    mutex
        .lock()
        .map_err(|_| OpError::Persistence("store lock poisoned".to_owned()))
}

/* a timeout leaves the outcome unknown */
async fn run_blocking<T, F>(work: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, OpError> + Send + 'static,
{
    match tokio::time::timeout(OP_TIMEOUT, tokio::task::spawn_blocking(work)).await {
        Err(_) => Err(OpError::Persistence(
            "store operation timed out; outcome unknown".to_owned(),
        )),
        Ok(Err(join)) => Err(OpError::Persistence(format!("store task failed: {join}"))),
        Ok(Ok(result)) => result,
    }
}

#[cfg(test)]
#[path = "store-read-tests.rs"]
mod read_tests;

#[cfg(test)]
#[path = "store-read-http-tests.rs"]
mod read_http_tests;
