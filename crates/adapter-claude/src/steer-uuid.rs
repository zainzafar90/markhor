use uuid::Uuid;
use zenro_contract::ids::{CommandId, RunId};

/* the run's tag: enough to tell its steers from any other run's */
const RUN_TAG: usize = 6;
const VERSION_BYTE: usize = 6;
const VARIANT_BYTE: usize = 8;

/* a stable 128-bit mix; std's hasher may change between releases */
fn mix(parts: &[&[u8]]) -> [u8; 16] {
    let mut low = 0xcbf2_9ce4_8422_2325_u64;
    let mut high = 0x8422_2325_cbf2_9ce4_u64;

    for byte in parts.iter().flat_map(|part| part.iter()) {
        low = (low ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        high = (high.rotate_left(5) ^ u64::from(*byte)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }

    let mut bytes = [0; 16];

    bytes[..8].copy_from_slice(&finish(low ^ high.rotate_left(32)).to_be_bytes());
    bytes[8..].copy_from_slice(&finish(high ^ low.rotate_left(17)).to_be_bytes());

    bytes
}

fn finish(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);

    value ^ (value >> 31)
}

fn run_tag(run_id: RunId) -> [u8; 16] {
    mix(&[b"zenro-steer-run", run_id.0.as_bytes()])
}

/* Claude stores a steer under this uuid, so recovery needs no saved list */
pub fn steer_uuid(run_id: RunId, command_id: CommandId) -> Uuid {
    let tag = run_tag(run_id);
    let mut bytes = mix(&[
        b"zenro-steer-command",
        run_id.0.as_bytes(),
        command_id.0.as_bytes(),
    ]);

    bytes[..RUN_TAG].copy_from_slice(&tag[..RUN_TAG]);
    bytes[VERSION_BYTE] = 0x80 | (bytes[VERSION_BYTE] & 0x0f);
    bytes[VARIANT_BYTE] = 0x80 | (bytes[VARIANT_BYTE] & 0x3f);

    Uuid::from_bytes(bytes)
}

/* a steer this run sent, whichever command it was */
pub fn is_steer_of(run_id: RunId, uuid: &str) -> bool {
    let Ok(uuid) = Uuid::parse_str(uuid) else {
        return false;
    };

    uuid.get_version_num() == 8 && uuid.as_bytes()[..RUN_TAG] == run_tag(run_id)[..RUN_TAG]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(text: &str) -> CommandId {
        CommandId(Uuid::parse_str(text).unwrap())
    }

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
    fn commands_that_differ_anywhere_get_different_uuids() {
        let run = RunId::new_v7();
        let first = command("018a0000-0002-7000-8000-0000deadbeef");
        let second = command("018a0000-0003-7000-8000-0000deadbeef");

        assert_ne!(steer_uuid(run, first), steer_uuid(run, second));
        assert_ne!(
            steer_uuid(run, first),
            steer_uuid(RunId(Uuid::from_u128(run.0.as_u128() ^ 1)), first)
        );
    }

    #[test]
    fn many_steers_of_one_run_never_collide() {
        let run = RunId::new_v7();
        let seen: std::collections::HashSet<Uuid> = (0..50_000)
            .map(|_| steer_uuid(run, CommandId::new_v7()))
            .collect();

        assert_eq!(seen.len(), 50_000);
    }
}
