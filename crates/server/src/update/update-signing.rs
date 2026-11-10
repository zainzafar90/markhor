use base64ct::{Base64, Encoding};
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};
use p256::pkcs8::DecodePublicKey;

use crate::update::download::fetch_checksum_file;
use crate::update::install_failure::Failure;
use crate::update::source::ReleaseSource;

/* set by scripts/release/release.sh; absent = no self-update */
const BAKED_KEY: Option<&str> = option_env!("MARKHOR_UPDATE_KEY");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateKey(VerifyingKey);

fn decode(text: &str) -> Option<Vec<u8>> {
    let packed: String = text.split_whitespace().collect();

    Base64::decode_vec(&packed).ok()
}

/* base64 DER public key, as update-key-create.sh prints */
pub fn parse_key(text: &str) -> Result<UpdateKey, String> {
    decode(text)
        .and_then(|der| VerifyingKey::from_public_key_der(&der).ok())
        .map(UpdateKey)
        .ok_or_else(|| "MARKHOR_UPDATE_KEY is not a base64 P-256 public key".to_owned())
}

pub fn baked_key() -> Result<Option<UpdateKey>, String> {
    BAKED_KEY
        .filter(|text| !text.trim().is_empty())
        .map(parse_key)
        .transpose()
}

impl UpdateKey {
    /* signature: base64 DER, from openssl dgst -sha256 -sign */
    pub fn verifies(&self, message: &[u8], signature: &str) -> bool {
        decode(signature)
            .and_then(|der| Signature::from_der(&der).ok())
            .is_some_and(|signature| self.0.verify(message, &signature).is_ok())
    }
}

/* checksum file, only once its signature verifies */
pub async fn signed_checksum_file(
    source: &ReleaseSource,
    asset: &str,
    current: &str,
) -> Result<String, Failure> {
    let key = source.key().ok_or(Failure::Signature)?;
    let sums_name = format!("{asset}.sha256");
    let sums = fetch_checksum_file(&source.download_url(&sums_name), current)
        .await
        .map_err(Failure::Download)?;
    let signature = fetch_checksum_file(&source.download_url(&format!("{sums_name}.sig")), current)
        .await
        .map_err(Failure::Download)?;

    match key.verifies(sums.as_bytes(), &signature) {
        true => Ok(sums),
        false => Err(Failure::Signature),
    }
}

#[cfg(test)]
pub mod test_key {
    use base64ct::{Base64, Encoding};
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::{Signature, SigningKey};
    use p256::pkcs8::EncodePublicKey;

    use super::{UpdateKey, parse_key};

    pub fn throwaway() -> (SigningKey, UpdateKey) {
        let signer = SigningKey::random(&mut rand_core::OsRng);
        let der = signer.verifying_key().to_public_key_der().unwrap();

        (
            signer,
            parse_key(&Base64::encode_string(der.as_bytes())).unwrap(),
        )
    }

    pub fn sign(signer: &SigningKey, message: &[u8]) -> String {
        let signature: Signature = signer.sign(message);

        Base64::encode_string(signature.to_der().as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::test_key::{sign, throwaway};
    use super::*;

    const SUMS: &[u8] = b"00  markhor-linux-x86_64.tar.gz\n";

    #[test]
    fn a_signature_from_the_matching_key_verifies() {
        let (signer, key) = throwaway();
        let signature = sign(&signer, SUMS);
        let (halves, tail) = signature.split_at(20);

        assert!(key.verifies(SUMS, &signature));
        assert!(key.verifies(SUMS, &format!("{halves}\n{tail}\n")));
    }

    #[test]
    fn another_key_other_bytes_or_junk_never_verify() {
        let (signer, key) = throwaway();
        let (_, other_key) = throwaway();
        let signature = sign(&signer, SUMS);

        assert!(!other_key.verifies(SUMS, &signature));
        assert!(!key.verifies(b"11  markhor-linux-x86_64.tar.gz\n", &signature));

        for junk in ["", "not base64!", "AAAA", "<html>Not Found</html>"] {
            assert!(!key.verifies(SUMS, junk), "{junk}");
        }
    }

    #[test]
    fn only_a_base64_p256_public_key_parses() {
        for junk in ["", "not base64!", "AAAA", &Base64::encode_string(&[4; 65])] {
            assert!(parse_key(junk).is_err(), "{junk}");
        }
    }
}
