use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use rusqlite::{Connection, Transaction, TransactionBehavior};
use tokio::sync::watch;
use zenro_contract::ids::Seq;

use crate::journal::read::journal_head;
use crate::op_error::OpError;
use crate::store::open::{EnvironmentMeta, open_reader, open_writer, validate_existing};

const OP_TIMEOUT: Duration = Duration::from_secs(10);
const READER_POOL_SIZE: usize = 4;

/* one writer; acknowledged only after COMMIT */
#[derive(Clone)]
pub struct Store {
    writer: Arc<Mutex<Connection>>,
    readers: Arc<Mutex<Vec<Connection>>>,
    head: Arc<watch::Sender<Seq>>,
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

            Ok(Self {
                writer: Arc::new(Mutex::new(writer)),
                readers: Arc::new(Mutex::new(Vec::new())),
                head: Arc::new(watch::channel(head).0),
                path,
                meta,
            })
        })
        .await
    }

    pub fn meta(&self) -> EnvironmentMeta {
        self.meta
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

        run_blocking(move || {
            let mut conn = lock_store(&writer)?;
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = op(&tx)?;
            let seq = journal_head(&tx)?;

            tx.commit()?;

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
        let readers = self.readers.clone();
        let path = self.path.clone();

        run_blocking(move || {
            let pooled = lock_store(&readers)?.pop();
            let mut conn = match pooled {
                Some(conn) => conn,
                None => open_reader(&path)?,
            };

            let result = op(&mut conn);
            let mut pool = lock_store(&readers)?;

            if pool.len() < READER_POOL_SIZE {
                pool.push(conn);
            }

            result
        })
        .await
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
