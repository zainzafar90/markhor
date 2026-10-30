use sha2::{Digest, Sha256};

use crate::access::token::{random_hex, same_secret};

/* minted as zenro_ so an old server or peer accepts it */
const PREFIX: &str = "zenro_";
/* tokens minted by a markhor_ build keep working */
const MARKHOR_PREFIX: &str = "markhor_";
const ID_BYTES: usize = 6;
const SECRET_BYTES: usize = 32;
const CODE_BYTES: usize = 16;
const NAME_MAX: usize = 64;

/* the token is shown once; only its hash is kept */
pub struct NewDeviceToken {
    pub device_id: String,
    pub token: String,
    pub token_sha256: String,
}

pub fn new_device_token() -> Result<NewDeviceToken, String> {
    let device_id = random_hex(ID_BYTES)?;
    let token = format!("{PREFIX}{device_id}_{}", random_hex(SECRET_BYTES)?);

    Ok(NewDeviceToken {
        token_sha256: sha256_hex(&token),
        device_id,
        token,
    })
}

pub fn new_pairing_code() -> Result<String, String> {
    random_hex(CODE_BYTES)
}

/* None: not shaped like a device token */
pub fn device_id_of(token: &str) -> Option<&str> {
    let rest = token
        .strip_prefix(PREFIX)
        .or_else(|| token.strip_prefix(MARKHOR_PREFIX))?;
    let (id, secret) = rest.split_once('_')?;

    (is_hex(id, ID_BYTES) && is_hex(secret, SECRET_BYTES)).then_some(id)
}

pub fn hash_matches(stored_sha256: &str, presented: &str) -> bool {
    same_secret(stored_sha256, &sha256_hex(presented))
}

pub fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn device_name(text: &str) -> Result<String, String> {
    let name = text.trim();
    let length = name.chars().count();

    if length == 0 || length > NAME_MAX || name.chars().any(char::is_control) {
        return Err(format!(
            "device name must be 1 to {NAME_MAX} printable characters"
        ));
    }

    Ok(name.to_owned())
}

fn is_hex(text: &str, bytes: usize) -> bool {
    text.len() == bytes * 2 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minted_token_carries_its_id_and_matches_only_its_hash() {
        let minted = new_device_token().unwrap();

        assert_eq!(device_id_of(&minted.token), Some(minted.device_id.as_str()));
        assert!(hash_matches(&minted.token_sha256, &minted.token));
        assert!(!hash_matches(
            &minted.token_sha256,
            &format!("{}0", minted.token)
        ));
        assert_ne!(minted.token_sha256, minted.token);
    }

    #[test]
    fn a_token_minted_before_the_rename_still_names_its_device() {
        let old = format!("zenro_{}_{}", "a1".repeat(6), "b2".repeat(32));

        assert_eq!(device_id_of(&old), Some("a1a1a1a1a1a1"));
        assert!(new_device_token().unwrap().token.starts_with("zenro_"));
    }

    #[test]
    fn a_markhor_prefixed_token_is_still_accepted() {
        let token = format!("markhor_{}_{}", "a1".repeat(6), "b2".repeat(32));

        assert_eq!(device_id_of(&token), Some("a1a1a1a1a1a1"));
    }

    #[test]
    fn master_tokens_and_junk_are_not_device_tokens() {
        for text in ["a".repeat(64), "markhor_abc_def".to_owned(), String::new()] {
            assert_eq!(device_id_of(&text), None, "{text}");
        }
    }

    #[test]
    fn device_names_must_be_short_and_printable() {
        assert_eq!(device_name("  Zain's iPhone ").unwrap(), "Zain's iPhone");

        for bad in ["", "   ", "a\nb", &"x".repeat(65)] {
            assert!(device_name(bad).is_err(), "{bad:?}");
        }
    }
}
