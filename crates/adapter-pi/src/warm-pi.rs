use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{ChildStderr, ChildStdout};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::ConversationId;
use zenro_contract::warm::{Parking, WarmRelease, released};

use crate::adapter::Timeouts;
use crate::ending::TurnEnd;
use crate::extension::GuardExtension;
use crate::group::{Cleanup, ProcessGroup};
use crate::stdin::{StdinLink, spawn_writer};

pub type StdoutLines = Lines<BufReader<ChildStdout>>;

/* fields drop in order: kill, then remove guard */
pub struct LivePi {
    pub lines: StdoutLines,
    pub stdin: StdinLink,
    /* dropping it aborts the pipe tasks */
    _tasks: JoinSet<()>,
    pub group: ProcessGroup,
    /* kept until pi exits */
    _extension: Option<GuardExtension>,
}

pub enum Agent {
    Cold {
        group: ProcessGroup,
        extension: Option<GuardExtension>,
    },
    Warm(LivePi),
}

impl Agent {
    pub fn leader(&self) -> u32 {
        match self {
            Self::Cold { group, .. } => group.leader(),
            Self::Warm(live) => live.group.leader(),
        }
    }
}

impl LivePi {
    /* Err: pipes missing; caller stops the group */
    pub fn attach(
        mut group: ProcessGroup,
        extension: Option<GuardExtension>,
    ) -> Result<Self, Box<(ProcessGroup, Option<GuardExtension>)>> {
        let mut tasks = JoinSet::new();
        let (stdin, stdout, stderr) = group.pipes();

        if let Some(stderr) = stderr {
            tasks.spawn(log_stderr(stderr));
        }

        let (Some(stdin), Some(stdout)) = (stdin, stdout) else {
            return Err(Box::new((group, extension)));
        };

        Ok(Self {
            lines: BufReader::new(stdout).lines(),
            stdin: spawn_writer(stdin, &mut tasks),
            _tasks: tasks,
            group,
            _extension: extension,
        })
    }
}

/* parked before Ended: the next turn may follow */
pub async fn park(
    parking: &Parking<LivePi>,
    conversation_id: ConversationId,
    live: LivePi,
    events: &mpsc::Sender<AdapterEvent>,
) {
    let ended = TurnEnd::new(TurnEndStatus::Completed, None).into_event();

    parking
        .park_and_report(conversation_id, live, events, ended)
        .await;
}

/* EOF, then TERM, KILL; Unknown keeps the record */
pub fn release_parked(
    parking: &Parking<LivePi>,
    conversation_id: ConversationId,
    timeouts: Timeouts,
) -> WarmRelease {
    let Some(mut live) = parking.take(conversation_id) else {
        return released();
    };

    Box::pin(async move {
        live.stdin.close();

        match live.group.stop(&timeouts).await {
            Cleanup::Reaped => Ok(()),
            Cleanup::Unknown(error) => Err(error),
        }
    })
}

async fn log_stderr(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => tracing::debug!(%line, "pi stderr"),
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "pi stderr read failed");

                return;
            }
        }
    }
}
