use std::sync::{Arc, Mutex};
use std::time::Duration;

use markhor_contract::ids::{ConversationId, TerminalId};
use markhor_contract::terminal::{EndReason, TerminalInfo};
use tokio::process::Child;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::sync::poison_lock::lock;
use crate::terminal::end::has_shell_jobs;
use crate::terminal::input_limit::InputLimit;
use crate::terminal::input_log::InputLog;
use crate::terminal::pty::{Launch, Pty, open_pty};
use crate::terminal::session_input::InputState;
use crate::terminal::shared::Shared;
use crate::terminal::track::Tracked;
use crate::terminal::viewer_sizes::ViewerSizes;

pub use crate::terminal::supervise::supervise;

pub struct StartArgs {
    pub id: TerminalId,
    pub conversation: ConversationId,
    pub owner: String,
    pub started_at: String,
    pub launch: Launch,
    pub idle_limit: Duration,
}

/* the session plus what only its supervisor owns */
pub struct Running {
    pub session: Arc<Session>,
    pub(super) child: Child,
    pub(super) stop: watch::Receiver<Option<EndReason>>,
}

pub struct Session {
    pub id: TerminalId,
    pub conversation: ConversationId,
    /* a device id or host, for logs */
    pub owner: String,
    pub shared: Arc<Shared>,
    pub(super) pty: Pty,
    pub(super) idle_limit: Duration,
    pub(super) tracked: Tracked,
    started_at: String,
    pub(super) size: Mutex<(u16, u16)>,
    pub(super) viewers: Mutex<ViewerSizes>,
    pub(super) input: tokio::sync::Mutex<InputState>,
    stop: watch::Sender<Option<EndReason>>,
}

impl Session {
    pub fn start(args: StartArgs) -> Result<Running, String> {
        let size = (args.launch.cols, args.launch.rows);
        let shared = Shared::new(&args.launch.hidden);
        let (pty, child) = open_pty(args.launch)?;
        let (stop, stopped) = watch::channel(None);
        let session = Arc::new(Self {
            id: args.id,
            conversation: args.conversation,
            owner: args.owner,
            shared,
            pty,
            idle_limit: args.idle_limit,
            tracked: Tracked::default(),
            started_at: args.started_at,
            size: Mutex::new(size),
            viewers: Mutex::default(),
            input: tokio::sync::Mutex::new(InputState {
                log: InputLog::default(),
                limit: InputLimit::new(Instant::now()),
            }),
            stop,
        });

        Ok(Running {
            session,
            child,
            stop: stopped,
        })
    }

    pub fn group(&self) -> u32 {
        self.pty.group
    }

    pub fn tty(&self) -> &str {
        &self.pty.tty
    }

    /* full-screen apps repaint on SIGWINCH */
    pub fn nudge_redraw(&self) -> Result<bool, String> {
        self.pty.nudge_foreground()
    }

    /* first reason wins; a later one changes nothing */
    pub fn request_end(&self, reason: EndReason) {
        self.stop.send_if_modified(|current| {
            if current.is_some() {
                return false;
            }

            *current = Some(reason);

            true
        });
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        self.pty.resize(cols, rows)?;
        *lock(&self.size) = (cols, rows);

        Ok(())
    }

    /* unreadable foreground counts as busy, so Close asks */
    fn live_busy(&self) -> bool {
        self.pty.is_busy().unwrap_or_else(|error| {
            tracing::warn!(terminal_id = %self.id, %error, "foreground unreadable");

            true
        })
    }

    /* background jobs count; foreground alone misses them */
    pub async fn info_now(&self) -> TerminalInfo {
        let mut info = self.info();

        if info.ended.is_none() && !info.busy {
            info.busy = self.has_other_jobs().await;
        }

        info
    }

    async fn has_other_jobs(&self) -> bool {
        match has_shell_jobs(&self.pty.tty, self.pty.group).await {
            Ok(jobs) => jobs,
            Err(error) => {
                tracing::warn!(terminal_id = %self.id, %error, "terminal jobs unreadable");

                true
            }
        }
    }

    pub fn info(&self) -> TerminalInfo {
        let (cols, rows) = *lock(&self.size);
        let ended = *self.shared.ended.borrow();
        let busy = ended.is_none() && self.live_busy();

        TerminalInfo {
            terminal_id: self.id,
            conversation_id: self.conversation,
            cols,
            rows,
            busy,
            started_at: self.started_at.clone(),
            ended,
            viewers: u32::try_from(lock(&self.viewers).count()).unwrap_or(u32::MAX),
        }
    }
}

#[cfg(test)]
#[path = "terminal-session-nudge-tests.rs"]
mod nudge_tests;
#[cfg(test)]
#[path = "terminal-session-stall-tests.rs"]
mod stall_tests;
#[cfg(test)]
#[path = "terminal-session-tests.rs"]
mod tests;
