use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

const CHUNK: usize = 1024 * 1024;

pub(crate) fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();

    name.push(suffix);

    name.into()
}

pub(crate) fn sidecars(path: &Path) -> (bool, bool) {
    (
        sidecar(path, "-wal").exists(),
        sidecar(path, "-shm").exists(),
    )
}

pub(crate) fn stamp(path: &Path) -> std::io::Result<(u64, SystemTime)> {
    let meta = std::fs::metadata(path)?;

    Ok((meta.len(), meta.modified()?))
}

fn timed_out() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::TimedOut, "copying the store timed out")
}

/* private from creation, never chmod after */
pub(crate) fn private_dir() -> std::io::Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();

    builder.prefix("markhor-opencode-");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }

    builder.tempdir()
}

fn create_private(to: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();

    options.write(true).create_new(true);

    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);

    options.open(to)
}

/* `left` is the shared byte budget */
pub(crate) fn copy_within(
    from: &Path,
    to: &Path,
    deadline: Instant,
    left: &mut u64,
) -> std::io::Result<()> {
    let mut source = File::open(from)?;
    let mut target = create_private(to)?;
    let mut buffer = vec![0u8; CHUNK];

    loop {
        if Instant::now() >= deadline {
            return Err(timed_out());
        }

        let read = source.read(&mut buffer)?;

        if read == 0 {
            return target.flush();
        }

        *left = left.checked_sub(read as u64).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::FileTooLarge, "store over the size cap")
        })?;

        target.write_all(&buffer[..read])?;
    }
}
