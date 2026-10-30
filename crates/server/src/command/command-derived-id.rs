use markhor_contract::ids::CommandId;
use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};

pub const AFTER_UNKNOWN: &[u8] = b"zenro-send-again";
pub const AFTER_FAILED: &[u8] = b"zenro-retry-failed";

/* web retry derives the same id */
pub fn derive_command_id(domain: &[u8], original: CommandId) -> CommandId {
    CommandId(uuid_from_digest(domain, &[original.0.as_bytes()]))
}

/* callers frame their parts */
pub fn uuid_from_digest(domain: &[u8], parts: &[&[u8]]) -> Uuid {
    let mut hasher = Sha256::new();

    hasher.update(domain);

    for part in parts {
        hasher.update(part);
    }

    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];

    for (slot, byte) in bytes.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }

    Builder::from_custom_bytes(bytes).into_uuid()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_input_gives_the_same_version_8_id() {
        let first = uuid_from_digest(b"d", &[b"a", b"b"]);

        assert_eq!(first, uuid_from_digest(b"d", &[b"a", b"b"]));
        assert_eq!(first.get_version_num(), 8);
    }

    #[test]
    fn parts_are_hashed_in_order_and_domains_apart() {
        let base = uuid_from_digest(b"d", &[b"a", b"b"]);

        assert_ne!(base, uuid_from_digest(b"d", &[b"b", b"a"]));
        assert_ne!(base, uuid_from_digest(b"e", &[b"a", b"b"]));
    }

    #[test]
    fn known_answers_match_the_web_derivation() {
        let original = CommandId(Uuid::parse_str("01890a5d-ac96-774b-bcce-b302099a8057").unwrap());

        assert_eq!(
            derive_command_id(AFTER_FAILED, original).to_string(),
            "cf02380f-ea2b-8147-b397-3d4bd385a4f8"
        );
        assert_eq!(
            derive_command_id(AFTER_UNKNOWN, original).to_string(),
            "8149fedc-aa76-85d8-8e6c-38e681333b44"
        );
    }
}
