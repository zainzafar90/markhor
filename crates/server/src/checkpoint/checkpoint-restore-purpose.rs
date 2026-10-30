use markhor_contract::ids::RunId;
use rusqlite::Connection;
use uuid::Uuid;

use crate::op_error::OpError;
use crate::rewind::settlement::Settlement;

pub enum RestorePurpose {
    Files { run: RunId, request_id: Uuid },
    Rewind(Settlement),
}

impl RestorePurpose {
    pub fn target(&self) -> (RunId, Uuid) {
        match self {
            Self::Files { run, request_id } => (*run, *request_id),
            Self::Rewind(settlement) => {
                (settlement.rewound.drops_run, settlement.rewound.rewind_id)
            }
        }
    }

    pub fn record(&self, conn: &Connection) -> Result<(), OpError> {
        if let Self::Rewind(settlement) = self {
            conn.execute(
                "UPDATE checkpoint_restores SET rewind = ?2 WHERE restore_id = ?1",
                rusqlite::params![
                    settlement.rewound.rewind_id.to_string(),
                    serde_json::to_string(settlement)?
                ],
            )?;
        }

        Ok(())
    }
}
