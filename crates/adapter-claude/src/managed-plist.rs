use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

pub const PLIST_PATH: &str = "/Library/Managed Preferences/com.anthropic.claudecode.plist";
const PLUTIL: &str = "/usr/bin/plutil";
const TIMEOUT: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(10);
const MAX_BYTES: u64 = 1024 * 1024;

#[derive(Debug, PartialEq)]
pub enum PlistError {
    Spawn(std::io::ErrorKind),
    Exit(Option<i32>),
    Timeout,
    TooLarge,
    NotUtf8,
}

pub fn is_plist(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "plist")
}

/* only called once the file exists */
pub fn plist_text(path: &Path) -> Option<String> {
    if !path.exists() {
        return None;
    }

    match plist_json(Path::new(PLUTIL), path, TIMEOUT) {
        Ok(json) => Some(json),
        Err(error) => {
            tracing::warn!(path = %path.display(), kind = ?error, "claude managed plist unreadable");

            None
        }
    }
}

fn plist_json(program: &Path, plist: &Path, limit: Duration) -> Result<String, PlistError> {
    let mut child = Command::new(program)
        .args(["-convert", "json", "-o", "-"])
        .arg(plist)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| PlistError::Spawn(error.kind()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or(PlistError::Spawn(std::io::ErrorKind::BrokenPipe))?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();

        stdout
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes)
    });
    let status = wait_within(&mut child, limit)?;
    let bytes = reader
        .join()
        .map_err(|_| PlistError::Spawn(std::io::ErrorKind::Other))?
        .map_err(|error| PlistError::Spawn(error.kind()))?;

    if bytes.len() as u64 > MAX_BYTES {
        return Err(PlistError::TooLarge);
    }

    if !status.success() {
        return Err(PlistError::Exit(status.code()));
    }

    String::from_utf8(bytes).map_err(|_| PlistError::NotUtf8)
}

fn wait_within(child: &mut std::process::Child, limit: Duration) -> Result<ExitStatus, PlistError> {
    let deadline = Instant::now() + limit;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(POLL),
            Ok(None) => {
                if let Err(error) = child.kill().and_then(|()| child.wait().map(drop)) {
                    tracing::warn!(kind = ?error.kind(), "plutil kill failed");
                }

                return Err(PlistError::Timeout);
            }
            Err(error) => return Err(PlistError::Spawn(error.kind())),
        }
    }
}

#[cfg(test)]
#[path = "managed-plist-tests.rs"]
mod tests;
