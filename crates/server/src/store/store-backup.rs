use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::access::private_file::lock_private_shared;
use crate::store::open::{BUSY_TIMEOUT, DATABASE_FILE, inspect, read_only_flags};
use crate::store::restore::sync_dir;

#[derive(Debug)]
pub struct BackupReport {
    pub path: PathBuf,
    pub bytes: u64,
}

/* no folder lock: WAL reader sees one snapshot */
pub fn backup_database(data_dir: &Path, to: &Path) -> Result<BackupReport, String> {
    if fs::symlink_metadata(to).is_ok() {
        return Err(exists(to));
    }

    let _restore = lock_private_shared(&data_dir.join(DATABASE_FILE))?;
    let source = open_markhor_source(data_dir)?;
    let temp = temp_path(to)?;
    let written = snapshot_into(&source, &temp).and_then(|()| publish(&temp, to));

    if let Err(error) = written {
        remove_temp(&temp);

        return Err(error);
    }

    sync_dir(folder_of(to))?;

    let bytes = fs::metadata(to)
        .map_err(|error| format!("cannot stat {}: {error}", to.display()))?
        .len();

    Ok(BackupReport {
        path: to.to_path_buf(),
        bytes,
    })
}

fn exists(to: &Path) -> String {
    format!("{} already exists; refusing to overwrite it", to.display())
}

fn remove_temp(temp: &Path) {
    match fs::remove_file(temp) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(path = %temp.display(), %error, "cannot remove a backup temp"),
    }
}

/* a link never replaces an existing file */
fn publish(temp: &Path, to: &Path) -> Result<(), String> {
    match fs::hard_link(temp, to) {
        Ok(()) => {
            remove_temp(temp);

            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(exists(to)),
        Err(error) if links_unsupported(&error) => Err(format!(
            "{} does not support safe backup publication; pick another folder",
            folder_of(to).display()
        )),
        Err(error) => Err(format!("cannot publish {}: {error}", to.display())),
    }
}

fn links_unsupported(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::Unsupported | io::ErrorKind::PermissionDenied
    )
}

fn folder_of(to: &Path) -> &Path {
    match to.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_backup_never_replaces_one_already_there() {
        let dir = tempfile::tempdir().unwrap();
        let (temp, to) = (dir.path().join(".b.tmp"), dir.path().join("b.db"));

        fs::write(&temp, b"slower").unwrap();
        fs::write(&to, b"newer").unwrap();

        assert!(publish(&temp, &to).unwrap_err().contains("already exists"));
        assert_eq!(fs::read(&to).unwrap(), b"newer");

        fs::remove_file(&to).unwrap();
        publish(&temp, &to).unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"slower");
        assert!(!temp.exists());
    }

    #[test]
    fn unsupported_links_are_classified_not_renamed() {
        assert!(links_unsupported(&io::Error::from(
            io::ErrorKind::Unsupported
        )));
        assert!(!links_unsupported(&io::Error::from(
            io::ErrorKind::NotFound
        )));
    }
}
