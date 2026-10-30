use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::stderr_tail::{StderrTail, exit_text};

use crate::acp_end::TurnEnd;
use crate::acp_process::{Cleanup, ProcessGroup};

pub fn explain(
    mut end: TurnEnd,
    (tail, group, died): (&StderrTail, &ProcessGroup, bool),
    cleanup: Cleanup,
) -> TurnEnd {
    if let Cleanup::Unknown(reason) = cleanup {
        end.status = TurnEndStatus::Unknown;
        end.error = Some(match end.error {
            Some(error) => format!("{error}; {reason}"),
            None => reason,
        });
    }

    let broken = matches!(end.status, TurnEndStatus::Failed | TurnEndStatus::Unknown);

    if let (true, true, Some(error)) = (died, broken, end.error.as_deref()) {
        let exit = exit_text(group.exit_status());

        end.error = Some(tail.explain(&format!("{error} ({exit})")));
    }

    end
}
