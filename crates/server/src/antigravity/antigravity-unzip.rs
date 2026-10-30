use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::antigravity::error::{InstallError, Limits};

/* links and devices never extract */
fn is_plain(mode: Option<u32>) -> bool {
    mode.is_none_or(|mode| matches!(mode & 0o170000, 0 | 0o040000 | 0o100000))
}

fn target(dest: &Path, name: Option<PathBuf>, mode: Option<u32>) -> Result<PathBuf, InstallError> {
    match (name, is_plain(mode)) {
        (Some(name), true) => Ok(dest.join(name)),
        _ => Err(InstallError::Archive),
    }
}

fn write_entry(entry: &mut impl Read, path: &Path, room: u64) -> Result<u64, InstallError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut file = std::fs::File::create(path)?;
    /* one byte past the room proves an overrun */
    let copied = std::io::copy(&mut entry.take(room + 1), &mut file)?;

    file.flush()?;

    match copied > room {
        true => Err(InstallError::Archive),
        false => Ok(copied),
    }
}

fn extract_all(archive_path: &Path, dest: &Path, limits: &Limits) -> Result<(), InstallError> {
    let file = std::fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| InstallError::Archive)?;

    if archive.len() > limits.max_entries {
        return Err(InstallError::Archive);
    }

    let mut unpacked = 0_u64;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| InstallError::Archive)?;
        let path = target(dest, entry.enclosed_name(), entry.unix_mode())?;

        if entry.is_dir() {
            std::fs::create_dir_all(&path)?;

            continue;
        }

        unpacked += write_entry(&mut entry, &path, limits.max_unpacked - unpacked)?;
    }

    Ok(())
}

/* the extracted files keep default (non-executable) modes */
pub async fn unzip(
    archive_path: PathBuf,
    dest: PathBuf,
    limits: Limits,
) -> Result<(), InstallError> {
    tokio::task::spawn_blocking(move || extract_all(&archive_path, &dest, &limits))
        .await
        .map_err(|_| InstallError::Archive)?
}

#[cfg(unix)]
pub fn make_executable(dir: &Path) -> Result<(), InstallError> {
    use std::os::unix::fs::PermissionsExt;

    for item in std::fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();

        if item.file_type()?.is_dir() {
            make_executable(&path)?;
        } else {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
        }
    }

    Ok(())
}
