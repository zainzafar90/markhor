const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/* opencode serve takes HTTP Basic, user opencode */
pub const USERNAME: &str = "opencode";

pub fn new_password() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn basic_authorization(password: &str) -> String {
    format!(
        "Basic {}",
        base64(format!("{USERNAME}:{password}").as_bytes())
    )
}

fn base64(input: &[u8]) -> String {
    let mut encoded = String::with_capacity(input.len().div_ceil(3) * 4);

    for chunk in input.chunks(3) {
        let byte = |index: usize| u32::from(chunk.get(index).copied().unwrap_or(0));
        let triple = (byte(0) << 16) | (byte(1) << 8) | byte(2);

        for position in 0..4 {
            if position > chunk.len() {
                encoded.push('=');

                continue;
            }

            let index = (triple >> (18 - 6 * position)) & 63;

            encoded.push(char::from(ALPHABET[index as usize]));
        }
    }

    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        let vectors = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];

        for (input, expected) in vectors {
            assert_eq!(base64(input.as_bytes()), expected);
        }
    }

    #[test]
    fn passwords_are_random_and_basic_header_is_formed() {
        assert_ne!(new_password(), new_password());
        assert_eq!(basic_authorization("pw"), "Basic b3BlbmNvZGU6cHc=");
    }
}
