use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

pub const TOKEN_FILE: &str = "token";
const TOKEN_BYTES: usize = 32;

pub struct AccessToken(String);

impl fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccessToken(redacted)")
    }
}

impl AccessToken {
    pub fn matches(&self, presented: &str) -> bool {
        same_secret(&self.0, presented)
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }
}

/* constant time; never short-circuits on content */
pub fn same_secret(expected: &str, presented: &str) -> bool {
    let expected = expected.as_bytes();
    let presented = presented.as_bytes();

    if expected.len() != presented.len() {
        return false;
    }

    expected
        .iter()
        .zip(presented)
        .fold(0u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

pub fn load_or_create_token(data_dir: &Path) -> Result<AccessToken, String> {
    let path = data_dir.join(TOKEN_FILE);

    if path.exists() {
        return load_token(&path);
    }

    let token = random_hex(TOKEN_BYTES)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;

    file.write_all(token.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;

    Ok(AccessToken(token))
}

pub fn load_existing_token(data_dir: &Path) -> Result<AccessToken, String> {
    let path = data_dir.join(TOKEN_FILE);

    if !path.exists() {
        return Err(format!(
            "{} has no token yet; start markhor serve once to create it",
            data_dir.display()
        ));
    }

    load_token(&path)
}

fn load_token(path: &Path) -> Result<AccessToken, String> {
    let metadata =
        fs::metadata(path).map_err(|error| format!("cannot stat token file: {error}"))?;

    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(format!(
            "{} must be mode 0600; refusing to use a readable token",
            path.display()
        ));
    }

    let token = fs::read_to_string(path)
        .map_err(|error| format!("cannot read token file: {error}"))?
        .trim()
        .to_owned();

    let valid =
        token.len() == TOKEN_BYTES * 2 && token.bytes().all(|byte| byte.is_ascii_hexdigit());

    if !valid {
        return Err(format!("{} does not hold a valid token", path.display()));
    }

    Ok(AccessToken(token))
}

pub fn random_hex(count: usize) -> Result<String, String> {
    let mut bytes = vec![0u8; count];

    fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .map_err(|error| format!("cannot read /dev/urandom: {error}"))?;

    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_is_created_once_with_private_mode() {
        let dir = tempfile::tempdir().unwrap();
        let first = load_or_create_token(dir.path()).unwrap();
        let second = load_or_create_token(dir.path()).unwrap();
        let mode = fs::metadata(dir.path().join(TOKEN_FILE))
            .unwrap()
            .permissions()
            .mode();

        assert_eq!(first.reveal(), second.reveal());
        assert_eq!(mode & 0o777, 0o600);
        assert!(first.matches(second.reveal()));
        assert!(!first.matches("nope"));
    }

    #[test]
    fn readable_token_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(TOKEN_FILE);

        fs::write(&path, "a".repeat(64)).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

        assert!(load_or_create_token(dir.path()).is_err());
    }
}
