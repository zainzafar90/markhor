use markhor_contract::ids::{CommandId, RunId};
use uuid::Uuid;

/* hash domains keep the old name: ids must not change */
/* the run's tag keeps two runs' steers apart */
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

#[cfg(test)]
mod tests {
    use super::*;

    fn command(text: &str) -> CommandId {
        CommandId(Uuid::parse_str(text).unwrap())
    }

    #[test]
    fn a_steer_uuid_keeps_its_value_from_before_the_rename() {
        let run = RunId(Uuid::parse_str("018a0000-0001-7000-8000-00000000000a").unwrap());
        let sent = command("018a0000-0002-7000-8000-0000deadbeef");

        assert_eq!(
            steer_uuid(run, sent).to_string(),
            "968f169e-2215-8eb2-ad5e-dfcc51028579"
        );
    }

    #[test]
    fn a_steer_is_not_the_prompt_nor_another_runs_steer() {
        let run = RunId::new_v7();
        let command = CommandId::new_v7();

        assert_ne!(steer_uuid(run, command).as_u128(), run.0.as_u128());
        assert_ne!(
            steer_uuid(run, command),
            steer_uuid(RunId::new_v7(), command)
        );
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
