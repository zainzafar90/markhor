use std::fs;
use std::io::Read;
use std::path::Path;

pub(crate) const MAX_FILE_BYTES: u64 = 64 * 1024;

/* a fifo would block a plain open */
fn open_nonblocking(path: &Path) -> Option<fs::File> {
    let mut options = fs::OpenOptions::new();

    options.read(true);

    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);

    options.open(path).ok()
}

pub(crate) fn read_capped(path: &Path) -> Option<String> {
    let mut text = String::new();
    let file = open_nonblocking(path)?;
    let meta = file.metadata().ok()?;

    if !meta.is_file() {
        return None;
    }

    if meta.len() > MAX_FILE_BYTES {
        tracing::debug!(path = %path.display(), "opencode file over the byte cap");

        return None;
    }

    file.take(MAX_FILE_BYTES).read_to_string(&mut text).ok()?;

    Some(text)
}
