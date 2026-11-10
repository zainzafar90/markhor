use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::access::private_file::lock_private_shared;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, inspect, read_only_flags};

#[derive(Debug)]
pub struct BackupReport {
    pub path: PathBuf,
    pub bytes: u64,
}

/* no folder lock: WAL reader sees one snapshot */
pub fn backup_database(data_dir: &Path, to: &Path) -> Result<BackupReport, String> {
    if fs::symlink_metadata(to).is_ok() {
        return Err(format!(
            "{} already exists; refusing to overwrite it",
            to.display()
        ));
    }

    let _restore = lock_private_shared(&data_dir.join(DATABASE_FILE))?;
    let source = open_markhor_source(data_dir)?;
    let temp = temp_path(to)?;
    let written = snapshot_into(&source, &temp).and_then(|()| {
        fs::rename(&temp, to)
            .map_err(|error| format!("cannot move backup into {}: {error}", to.display()))
    });

    if let Err(error) = written {
        let _ = fs::remove_file(&temp);

        return Err(error);
    }

    let bytes = fs::metadata(to)
        .map_err(|error| format!("cannot stat {}: {error}", to.display()))?
        .len();

    Ok(BackupReport {
        path: to.to_path_buf(),
        bytes,
    })
}

fn open_markhor_source(data_dir: &Path) -> Result<Connection, String> {
    let path = data_dir.join(DATABASE_FILE);
    let missing = format!("{} holds no markhor database", data_dir.display());

    if !path.is_file() {
        return Err(missing);
    }

    let conn = Connection::open_with_flags(&path, read_only_flags())
        .and_then(|conn| conn.busy_timeout(BUSY_TIMEOUT).map(|()| conn))
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;

    match inspect(&conn) {
        Ok(Some(_)) => Ok(conn),
        Ok(None) => Err(missing),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn temp_path(to: &Path) -> Result<PathBuf, String> {
    let name = to
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{} needs a UTF-8 file name", to.display()))?;

    Ok(to.with_file_name(format!(".{name}.tmp-{}", std::process::id())))
}

/* pre-created empty so it is never world-readable */
fn snapshot_into(source: &Connection, temp: &Path) -> Result<(), String> {
    let target = temp
        .to_str()
        .ok_or_else(|| format!("{} is not UTF-8", temp.display()))?;

    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(temp)
        .map_err(|error| format!("cannot create {}: {error}", temp.display()))?;

    source
        .execute("VACUUM INTO ?1", [target])
        .map_err(|error| format!("snapshot failed: {error}"))?;

    File::open(temp)
        .and_then(|file| file.sync_all())
        .map_err(|error| format!("cannot sync {}: {error}", temp.display()))
}
