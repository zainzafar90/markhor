use std::io::Write;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use crate::platform::speech_voice::{Ended, SpeechError, check_text};

const POLL: Duration = Duration::from_millis(40);
const POLL_PAUSED: Duration = Duration::from_millis(250);

struct Active {
    id: u64,
    child: Child,
    paused: bool,
}

#[derive(Default)]
struct Inner {
    next: u64,
    active: Option<Active>,
}

impl Inner {
    /* kills and reaps, so no zombie and no late report */
    fn end_active(&mut self) {
        let Some(mut active) = self.active.take() else {
            return;
        };

        if let Err(error) = active.child.kill() {
            log::warn!("cannot stop the macOS voice: {error}");
        }

        if let Err(error) = active.child.wait() {
            log::warn!("cannot reap the macOS voice: {error}");
        }
    }
}

/* one reading at a time; the voice is a child process */
#[derive(Default, Clone)]
pub struct SpeechOut {
    inner: Arc<Mutex<Inner>>,
}

fn lock(inner: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn ended_for(status: ExitStatus) -> Ended {
    if status.success() {
        Ended::Finished
    } else {
        Ended::Failed(format!("The macOS voice stopped with an error ({status})"))
    }
}

fn feed(stdin: Option<ChildStdin>, text: String) {
    let Some(mut stdin) = stdin else {
        return;
    };

    thread::spawn(move || {
        if let Err(error) = stdin.write_all(text.as_bytes()) {
            log::warn!("the macOS voice stopped listening before the text was sent: {error}");
        }
    });
}

fn watch(inner: Arc<Mutex<Inner>>, id: u64, on_end: impl FnOnce(Ended) + Send + 'static) {
    thread::spawn(move || {
        loop {
            let mut guard = lock(&inner);
            let Some(active) = guard.active.as_mut().filter(|active| active.id == id) else {
                return;
            };
            let wait = if active.paused { POLL_PAUSED } else { POLL };

            match active.child.try_wait() {
                Ok(None) => {
                    drop(guard);
                    thread::sleep(wait);
                }
                Ok(Some(status)) => {
                    guard.active = None;
                    drop(guard);
                    on_end(ended_for(status));
                    return;
                }
                Err(error) => {
                    guard.active = None;
                    drop(guard);
                    on_end(Ended::Failed(format!(
                        "Cannot watch the macOS voice: {error}"
                    )));
                    return;
                }
            }
        }
    });
}

impl SpeechOut {
    /* replaces any reading; on_end runs once, and not after a stop */
    pub fn speak(
        &self,
        mut command: Command,
        text: &str,
        on_end: impl FnOnce(Ended) + Send + 'static,
    ) -> Result<(), SpeechError> {
        check_text(text)?;
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let mut inner = lock(&self.inner);

        inner.end_active();

        let mut child = command
            .spawn()
            .map_err(|error| SpeechError::Spawn(error.to_string()))?;
        let stdin = child.stdin.take();

        inner.next += 1;

        let id = inner.next;

        inner.active = Some(Active {
            id,
            child,
            paused: false,
        });
        drop(inner);
        feed(stdin, text.to_owned());
        watch(Arc::clone(&self.inner), id, on_end);
        Ok(())
    }

    pub fn pause(&self) -> Result<(), SpeechError> {
        self.signal(libc::SIGSTOP, true)
    }

    pub fn resume(&self) -> Result<(), SpeechError> {
        self.signal(libc::SIGCONT, false)
    }

    pub fn stop(&self) {
        lock(&self.inner).end_active();
    }

    fn signal(&self, signal: i32, paused: bool) -> Result<(), SpeechError> {
        let mut inner = lock(&self.inner);
        let active = inner.active.as_mut().ok_or(SpeechError::NothingPlaying)?;

        if active.paused == paused {
            return Ok(());
        }

        let pid = i32::try_from(active.child.id())
            .map_err(|error| SpeechError::Signal(error.to_string()))?;

        /* SAFETY: reaped only under this lock, so the pid is still ours */
        if unsafe { libc::kill(pid, signal) } != 0 {
            return Err(SpeechError::Signal(
                std::io::Error::last_os_error().to_string(),
            ));
        }

        active.paused = paused;
        Ok(())
    }

    #[cfg(test)]
    fn pid(&self) -> Option<u32> {
        lock(&self.inner)
            .active
            .as_ref()
            .map(|active| active.child.id())
    }
}

#[cfg(test)]
#[path = "speech-out-tests.rs"]
mod tests;
