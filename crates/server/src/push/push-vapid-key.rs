use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use base64ct::{Base64UrlUnpadded, Encoding};
use p256::ecdsa::SigningKey;
use rand_core::OsRng;

const KEY_FILE: &str = "push-vapid-key";

/* the server's VAPID identity; rotating it orphans subscriptions */
pub struct VapidKey {
    signing: SigningKey,
    public: String,
}

impl fmt::Debug for VapidKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VapidKey(public {})", self.public)
    }
}

impl VapidKey {
    pub fn new(signing: SigningKey) -> Self {
        let point = signing.verifying_key().to_encoded_point(false);
        let public = Base64UrlUnpadded::encode_string(point.as_bytes());

        Self { signing, public }
    }

    pub fn signing(&self) -> &SigningKey {
        &self.signing
    }

    /* base64url uncompressed point, as applicationServerKey wants */
    pub fn public_key(&self) -> &str {
        &self.public
    }
}

pub struct LoadedKey {
    pub key: VapidKey,
    pub created: bool,
}

pub fn load_or_create_vapid_key(data_dir: &Path) -> Result<LoadedKey, String> {
    let path = data_dir.join(KEY_FILE);

    if path.exists() {
        return load_key(&path).map(|key| LoadedKey {
            key,
            created: false,
        });
    }

    let signing = SigningKey::random(&mut OsRng);
    let encoded = Base64UrlUnpadded::encode_string(&signing.to_bytes());

    write_new_key(&path, &encoded)?;

    Ok(LoadedKey {
        key: VapidKey::new(signing),
        created: true,
    })
}

/* temp then rename: a crash never leaves a partial key that blocks boot */
fn write_new_key(path: &Path, encoded: &str) -> Result<(), String> {
    let temp = path.with_extension("tmp");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|error| format!("cannot create {}: {error}", temp.display()))?;

    file.write_all(encoded.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temp, path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;

    path.parent()
        .map_or(Ok(()), |dir| {
            fs::File::open(dir).and_then(|dir| dir.sync_all())
        })
        .map_err(|error| format!("cannot sync {}: {error}", path.display()))
}

fn load_key(path: &Path) -> Result<VapidKey, String> {
    let metadata = fs::metadata(path).map_err(|error| format!("cannot stat push key: {error}"))?;

    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(format!(
            "{} must be mode 0600; refusing to use a readable key",
            path.display()
        ));
    }

    let text =
        fs::read_to_string(path).map_err(|error| format!("cannot read push key: {error}"))?;
    let bytes = Base64UrlUnpadded::decode_vec(text.trim())
        .map_err(|_| format!("{} is not base64url", path.display()))?;
    let signing = SigningKey::from_slice(&bytes)
        .map_err(|_| format!("{} does not hold a P-256 key", path.display()))?;

    Ok(VapidKey::new(signing))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_is_created_once_with_private_mode_and_reloads_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let first = load_or_create_vapid_key(dir.path()).unwrap();
        let second = load_or_create_vapid_key(dir.path()).unwrap();
        let mode = fs::metadata(dir.path().join(KEY_FILE))
            .unwrap()
            .permissions()
            .mode();

        assert!(first.created);
        assert!(!second.created);
        assert_eq!(first.key.public_key(), second.key.public_key());
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(
            Base64UrlUnpadded::decode_vec(first.key.public_key())
                .unwrap()
                .len(),
            65
        );
    }

    #[test]
    fn a_failed_create_leaves_no_key_file_so_the_next_boot_makes_one() {
        let dir = tempfile::tempdir().unwrap();
        let squatter = dir.path().join(format!("{KEY_FILE}.tmp"));

        fs::create_dir(&squatter).unwrap();
        assert!(load_or_create_vapid_key(dir.path()).is_err());
        assert!(!dir.path().join(KEY_FILE).exists());

        fs::remove_dir(&squatter).unwrap();
        assert!(load_or_create_vapid_key(dir.path()).unwrap().created);
        assert!(!squatter.exists());
    }

    #[test]
    fn readable_or_garbled_key_file_is_refused_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KEY_FILE);

        fs::write(&path, "not a key").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(load_or_create_vapid_key(dir.path()).is_err());

        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(load_or_create_vapid_key(dir.path()).is_err());
    }
}
