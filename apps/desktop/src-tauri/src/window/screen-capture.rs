#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::ipc::Response;
use tauri::{State, Webview};

use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;
use crate::window::screen_capture_plan::{Finished, Outcome, capture_args, read_outcome};

/* user needs time to choose */
const TIMEOUT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(100);

static RUNNING: AtomicBool = AtomicBool::new(false);

struct Running;

impl Running {
    fn claim() -> Option<Running> {
        (!RUNNING.swap(true, Ordering::AcqRel)).then(|| Running)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}

fn random_name() -> Result<String, String> {
    let mut bytes = [0u8; 8];

    std::fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .map_err(|error| format!("cannot name the screenshot: {error}"))?;

    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/* private folder, removed on drop */
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn create() -> Result<ScratchDir, String> {
        use std::os::unix::fs::DirBuilderExt;

        let path = std::env::temp_dir().join(format!("markhor-capture-{}", random_name()?));

        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&path)
            .map_err(|error| format!("cannot prepare the screenshot: {error}"))?;

        Ok(ScratchDir(path))
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            log::warn!("cannot remove the screenshot folder: {error}");
        }
    }
}

fn run_capture(output: &Path) -> Result<Finished, String> {
    let mut child = Command::new("/usr/sbin/screencapture")
        .args(capture_args(output))
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start the screenshot tool: {error}"))?;
    let started = Instant::now();

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > TIMEOUT => {
                child
                    .kill()
                    .map_err(|error| format!("cannot stop the screenshot tool: {error}"))?;
                child
                    .wait()
                    .map_err(|error| format!("cannot reap the screenshot tool: {error}"))?;

                return Err("The screenshot timed out.".to_owned());
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(error) => return Err(format!("cannot watch the screenshot tool: {error}")),
        }
    };
    let mut stderr = String::new();

    if let Some(mut pipe) = child.stderr.take()
        && let Err(error) = pipe.read_to_string(&mut stderr)
    {
        log::warn!("cannot read screenshot tool output: {error}");
    }

    let file_bytes = std::fs::metadata(output).ok().map(|meta| meta.len());

    Ok(Finished {
        exited_ok: status.success(),
        stderr,
        file_bytes,
    })
}

/* empty bytes mean the user cancelled */
#[cfg(target_os = "macos")]
fn take() -> Result<Vec<u8>, String> {
    let _claim = Running::claim().ok_or("A screenshot is already in progress.")?;
    let scratch = ScratchDir::create()?;
    let output = scratch.0.join("shot.png");
    let done = run_capture(&output)?;

    match read_outcome(&done)? {
        Outcome::Cancelled => Ok(Vec::new()),
        Outcome::Taken => {
            std::fs::read(&output).map_err(|error| format!("cannot read the screenshot: {error}"))
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn take() -> Result<Vec<u8>, String> {
    Err("Screenshots are available on Mac only.".to_owned())
}

#[tauri::command]
pub async fn screen_capture_window(
    webview: Webview,
    shell: State<'_, Shell>,
) -> Result<Response, String> {
    if !from_server_page(&webview, &shell) {
        return Err("screenshots start only from Markhor's own page".to_owned());
    }

    tauri::async_runtime::spawn_blocking(take)
        .await
        .map_err(|error| format!("the screenshot stopped early: {error}"))?
        .map(Response::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_claims_keep_the_lock() {
        let first = Running::claim().expect("first claim");

        assert!(Running::claim().is_none());
        assert!(Running::claim().is_none());
        drop(first);
        assert!(Running::claim().is_some());
    }
}
