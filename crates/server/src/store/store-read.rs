use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use rusqlite::{Connection, InterruptHandle};

use super::{OP_TIMEOUT, READER_POOL_SIZE, Store, lock_store};
use crate::op_error::OpError;
use crate::store::open::open_reader;

struct ReadCancellation {
    stopped: AtomicBool,
    deadline: Instant,
    interrupt: Mutex<Option<InterruptHandle>>,
}

impl ReadCancellation {
    fn cancelled(&self) -> bool {
        self.stopped.load(Ordering::Acquire) || Instant::now() >= self.deadline
    }

    fn check(&self) -> Result<(), OpError> {
        if self.cancelled() {
            return Err(OpError::Persistence(
                "store read cancelled or timed out".to_owned(),
            ));
        }

        Ok(())
    }
}

struct CancelRead(Arc<ReadCancellation>);

impl Drop for CancelRead {
    fn drop(&mut self) {
        self.0.stopped.store(true, Ordering::Release);

        if let Ok(interrupt) = self.0.interrupt.lock()
            && let Some(handle) = interrupt.as_ref()
        {
            handle.interrupt();
        }
    }
}

pub(super) async fn read<T, F>(store: &Store, op: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce(&mut Connection) -> Result<T, OpError> + Send + 'static,
{
    let cancellation = Arc::new(ReadCancellation {
        stopped: AtomicBool::new(false),
        deadline: Instant::now() + OP_TIMEOUT,
        interrupt: Mutex::new(None),
    });
    let _cancel = CancelRead(cancellation.clone());
    let work = async {
        let permit = store
            .read_slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|error| OpError::Persistence(format!("reader admission failed: {error}")))?;
        let readers = store.readers.clone();
        let path = store.path.clone();

        tokio::task::spawn_blocking(move || {
            /* Abandoned workers retain their reader permit. */
            let _permit = permit;

            cancellation.check()?;

            let pooled = lock_store(&readers)?.pop();
            let mut conn = match pooled {
                Some(conn) => conn,
                None => open_reader(&path)?,
            };
            let progress = cancellation.clone();

            conn.progress_handler(1_000, Some(move || progress.cancelled()));
            *lock_store(&cancellation.interrupt)? = Some(conn.get_interrupt_handle());

            let result = cancellation.check().and_then(|()| op(&mut conn));

            /* Never interrupt a connection after pooling it. */
            lock_store(&cancellation.interrupt)?.take();
            conn.progress_handler(0, None::<fn() -> bool>);

            let mut pool = lock_store(&readers)?;

            if pool.len() < READER_POOL_SIZE {
                pool.push(conn);
            }

            cancellation.check()?;

            result
        })
        .await
        .map_err(|error| OpError::Persistence(format!("store read task failed: {error}")))?
    };

    tokio::time::timeout(OP_TIMEOUT, work)
        .await
        .map_err(|_| OpError::Persistence("store read timed out".to_owned()))?
}
