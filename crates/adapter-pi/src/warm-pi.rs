use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};
use zenro_contract::ids::ConversationId;
use zenro_contract::warm::{Parking, WarmRelease, released};

use crate::adapter::Timeouts;
use crate::ending::TurnEnd;
use crate::extension::GuardExtension;
use crate::group::ProcessGroup;
use crate::parked_pi::ParkedPi;
use crate::stderr_drain::StderrDrain;
use crate::stdin::{StdinLink, spawn_writer};

pub type StdoutLines = Lines<BufReader<ChildStdout>>;

/* fields drop in order: kill, then remove guard */
pub struct LivePi {
    pub lines: StdoutLines,
    pub stdin: StdinLink,
    pub stderr: StderrDrain,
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
    Warm(ParkedPi),
}

impl Agent {
    pub fn leader(&self) -> u32 {
        match self {
            Self::Cold { group, .. } => group.leader(),
            Self::Warm(parked) => parked.leader(),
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
        let stderr = StderrDrain::start(stderr);

        let (Some(stdin), Some(stdout)) = (stdin, stdout) else {
            return Err(Box::new((group, extension)));
        };

        Ok(Self {
            lines: BufReader::new(stdout).lines(),
            stdin: spawn_writer(stdin, &mut tasks),
            stderr,
            _tasks: tasks,
            group,
            _extension: extension,
        })
    }
}

/* parked before Ended: the next turn may follow */
pub async fn park(
    parking: &Parking<ParkedPi>,
    conversation_id: ConversationId,
    live: LivePi,
    events: &mpsc::Sender<AdapterEvent>,
    timeouts: Timeouts,
) {
    let ended = TurnEnd::new(TurnEndStatus::Completed, None).into_event();
    let parked = ParkedPi::park(live, timeouts);

    parking
        .park_and_report(conversation_id, parked, events, ended)
        .await;
}

/* EOF, then TERM, KILL; Unknown keeps the record */
pub fn release_parked(parking: &Parking<ParkedPi>, conversation_id: ConversationId) -> WarmRelease {
    match parking.take(conversation_id) {
        Some(parked) => parked.release(),
        None => released(),
    }
}
