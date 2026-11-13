use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

type Turns = Mutex<HashMap<PathBuf, Arc<TurnLock<()>>>>;

fn turns() -> &'static Turns {
    static TURNS: OnceLock<Turns> = OnceLock::new();

    TURNS.get_or_init(Turns::default)
}

/* a retry waits, then replays the finished clone */
pub async fn clone_turn(path: &Path) -> OwnedMutexGuard<()> {
    let lock = {
        let mut held = turns().lock().unwrap_or_else(PoisonError::into_inner);

        held.retain(|_, lock| Arc::strong_count(lock) > 1);
        held.entry(path.to_owned()).or_default().clone()
    };

    lock.lock_owned().await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn unique(name: &str) -> PathBuf {
        PathBuf::from(format!(
            "/clone-turn/{name}/{}",
            markhor_contract::ids::ProjectId::new_v7()
        ))
    }

    #[tokio::test]
    async fn a_second_clone_into_the_same_folder_waits_for_the_first() {
        let path = unique("same");
        let first = clone_turn(&path).await;
        let waiting = tokio::time::timeout(Duration::from_millis(50), clone_turn(&path)).await;

        assert!(waiting.is_err(), "joined while the first clone ran");

        drop(first);

        let second = tokio::time::timeout(Duration::from_secs(5), clone_turn(&path)).await;

        assert!(second.is_ok(), "never got its turn");
    }

    #[tokio::test]
    async fn clones_into_other_folders_do_not_wait() {
        let _held = clone_turn(&unique("a")).await;
        let other = tokio::time::timeout(Duration::from_secs(5), clone_turn(&unique("b"))).await;

        assert!(other.is_ok());
    }
}
