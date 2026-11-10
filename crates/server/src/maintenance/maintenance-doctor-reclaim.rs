use std::path::Path;

use rusqlite::Connection;

use crate::maintenance::doctor_check::Check;
use crate::maintenance::status_text::format_bytes;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, read_only_flags};

/* read-only pragmas: free pages times page size */
pub fn reclaimable_bytes(path: &Path) -> Result<u64, String> {
    let conn = Connection::open_with_flags(path, read_only_flags())
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let pragma = |name: &str| -> Result<u64, String> {
        conn.query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .map_err(|error| format!("cannot read {name}: {error}"))
    };

    Ok(pragma("freelist_count")? * pragma("page_size")?)
}

pub fn reclaim_message(bytes: u64) -> String {
    match bytes {
        0 => "nothing to reclaim".to_owned(),
        _ => format!(
            "{} reclaimable; stop the server and run markhor compact",
            format_bytes(bytes)
        ),
    }
}

/* none when there is no database yet */
pub fn reclaim_check(dir: &Path) -> Option<Check> {
    let path = dir.join(DATABASE_FILE);

    path.is_file().then(|| match reclaimable_bytes(&path) {
        Ok(bytes) => Check::pass("reclaimable", reclaim_message(bytes)),
        Err(error) => Check::warn("reclaimable", error, "check the database is readable"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deleted_rows_show_up_as_reclaimable_and_the_file_is_untouched() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join(DATABASE_FILE);
        let conn = Connection::open(&path).expect("opens");

        conn.execute_batch(
            "CREATE TABLE t (b BLOB);
             INSERT INTO t SELECT zeroblob(8192) FROM (WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20) SELECT i FROM n);",
        )
        .expect("fills");
        assert_eq!(reclaimable_bytes(&path), Ok(0));
        conn.execute_batch("DELETE FROM t").expect("deletes");
        drop(conn);

        let before = std::fs::metadata(&path).expect("size").len();
        let bytes = reclaimable_bytes(&path).expect("reads");

        assert!(bytes >= 20 * 8192);
        assert_eq!(std::fs::metadata(&path).expect("size").len(), before);
        assert!(reclaim_message(bytes).contains("markhor compact"));
        assert_eq!(reclaim_message(0), "nothing to reclaim");
    }

    #[test]
    fn no_database_means_no_line() {
        let dir = tempfile::tempdir().expect("temp dir");

        assert!(reclaim_check(dir.path()).is_none());
    }
}
