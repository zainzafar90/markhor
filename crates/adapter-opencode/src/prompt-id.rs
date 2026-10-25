use zenro_contract::ids::RunId;

const BASE62: &[u8; 62] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/* OpenCode orders messages by id; mint its ascending form */
pub fn prompt_message_id(run_id: RunId) -> String {
    let bytes = run_id.0.as_bytes();
    let millis = bytes[..6]
        .iter()
        .fold(0u64, |stamp, byte| (stamp << 8) | u64::from(*byte));
    let stamp = millis.wrapping_mul(0x1000).wrapping_add(1) & 0xFFFF_FFFF_FFFF;
    let random: String = bytes[2..]
        .iter()
        .map(|byte| char::from(BASE62[usize::from(*byte) % BASE62.len()]))
        .collect();

    format!("msg_{stamp:012x}{random}")
}
