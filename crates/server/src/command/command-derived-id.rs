use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};

/* same domain and parts, same id; callers frame their parts */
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
}
