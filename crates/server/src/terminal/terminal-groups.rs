use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* for the boot sweep: a shell group and when its leader started */
pub fn record_group(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "INSERT OR REPLACE INTO terminal_groups (process_group, start_marker) VALUES (?1, ?2)",
        params![group, marker],
    )?;

    Ok(())
}

pub fn terminal_groups(conn: &Connection) -> Result<Vec<(u32, String)>, OpError> {
    let mut statement = conn.prepare(
        "SELECT process_group, start_marker FROM terminal_groups ORDER BY process_group",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* never a newer server's row for a reused group id */
pub fn forget_group(conn: &Connection, group: u32, marker: &str) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM terminal_groups WHERE process_group = ?1 AND start_marker = ?2",
        params![group, marker],
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::handle::Store;

    async fn store() -> (Store, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();

        (store, dir)
    }

    #[tokio::test]
    async fn a_recorded_shell_group_is_listed_for_the_boot_sweep_until_forgotten() {
        let (store, _dir) = store().await;

        store
            .write(|tx| record_group(tx, 4242, "started 1"))
            .await
            .unwrap();

        let listed = store.read(|conn| terminal_groups(conn)).await.unwrap();

        assert_eq!(listed, vec![(4242, "started 1".to_owned())]);

        store
            .write(|tx| forget_group(tx, 4242, "started 1"))
            .await
            .unwrap();

        assert!(
            store
                .read(|conn| terminal_groups(conn))
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn forgetting_with_another_start_time_keeps_the_row_of_a_reused_group_id() {
        let (store, _dir) = store().await;

        store
            .write(|tx| record_group(tx, 4242, "new owner"))
            .await
            .unwrap();
        store
            .write(|tx| forget_group(tx, 4242, "old owner"))
            .await
            .unwrap();

        let listed = store.read(|conn| terminal_groups(conn)).await.unwrap();

        assert_eq!(listed.len(), 1);
    }
}
