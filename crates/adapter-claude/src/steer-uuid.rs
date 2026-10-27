use uuid::Uuid;
use zenro_contract::ids::{CommandId, RunId};

/* v7 counters differ within the first 12 bytes */
const RUN_PREFIX: usize = 12;
const VERSION_BYTE: usize = 6;
const OWN_VERSION: u8 = 0x80;

/* Claude stores a steer under this uuid, so recovery needs no saved list */
pub fn steer_uuid(run_id: RunId, command_id: CommandId) -> Uuid {
    let mut bytes = *run_id.0.as_bytes();

    bytes[VERSION_BYTE] = OWN_VERSION | (bytes[VERSION_BYTE] & 0x0f);
    bytes[RUN_PREFIX..].copy_from_slice(&command_id.0.as_bytes()[RUN_PREFIX..]);

    Uuid::from_bytes(bytes)
}

/* a steer this run sent, whichever command it was */
pub fn is_steer_of(run_id: RunId, uuid: &str) -> bool {
    let Ok(uuid) = Uuid::parse_str(uuid) else {
        return false;
    };

    let own = steer_uuid(run_id, CommandId(run_id.0));

    own.as_bytes()[..RUN_PREFIX] == uuid.as_bytes()[..RUN_PREFIX]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_recognizes_only_its_own_steers() {
        let run = RunId::new_v7();
        let steer = steer_uuid(run, CommandId::new_v7());

        assert!(is_steer_of(run, &steer.to_string()));
        assert!(!is_steer_of(RunId::new_v7(), &steer.to_string()));
        assert!(
            !is_steer_of(run, &run.to_string()),
            "the prompt is not a steer"
        );
        assert!(!is_steer_of(run, "not a uuid"));
    }

    #[test]
    fn two_steers_of_one_run_differ() {
        let run = RunId::new_v7();

        assert_ne!(
            steer_uuid(run, CommandId::new_v7()),
            steer_uuid(run, CommandId::new_v7())
        );
    }
}
