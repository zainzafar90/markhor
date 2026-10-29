use sha2::{Digest, Sha256};
use uuid::Builder;
use zenro_contract::ids::CommandId;

pub const SEND_AGAIN: &str = "zenro-mobile-send-again";
pub const RETRY_FAILED: &str = "zenro-mobile-retry-failed";

/* same construction as the server's derived ids: a repeat tap replays one receipt */
pub fn derived_id(domain: &str, original: CommandId) -> CommandId {
    let mut hasher = Sha256::new();

    hasher.update(domain.as_bytes());
    hasher.update(original.0.as_bytes());

    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];

    for (slot, byte) in bytes.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }

    CommandId(Builder::from_custom_bytes(bytes).into_uuid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn original() -> CommandId {
        CommandId(Uuid::parse_str("01920000-0000-7000-8000-000000000001").unwrap())
    }

    #[test]
    fn ids_match_the_server_construction() {
        assert_eq!(
            derived_id(SEND_AGAIN, original()).to_string(),
            "091da359-7a7c-87cf-bfd9-205691adae3a"
        );
        assert_eq!(
            derived_id(RETRY_FAILED, original()).to_string(),
            "6a21ec79-98f7-8e2d-b9ff-8acb0d180dfa"
        );
    }

    #[test]
    fn an_id_is_version_8_and_the_same_every_time() {
        let first = derived_id(SEND_AGAIN, original());

        assert_eq!(first, derived_id(SEND_AGAIN, original()));
        assert_eq!(first.0.get_version_num(), 8);
    }
}
