use sha2::{Digest, Sha256};

const NAMESPACE: &str = "markhor-next-step-reply";

/* must match apps/web next-step-command-id.ts byte for byte */
pub fn reply_command_id(block_id: &str, index: usize) -> String {
    let digest = Sha256::digest(format!("{NAMESPACE}\0{index}\0{block_id}").as_bytes());
    let mut bytes = [0u8; 16];

    bytes.copy_from_slice(&digest[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x80;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    uuid::Uuid::from_bytes(bytes).to_string()
}
