use std::collections::HashMap;
use std::path::PathBuf;

/* longer names are never real paths */
pub const MAX_NAME_BYTES: usize = 4096;

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/* none unless whole hex bytes */
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || text.len() > MAX_NAME_BYTES * 2 {
        return None;
    }

    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

#[cfg(unix)]
pub fn os_path(raw: &[u8]) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;

    Some(PathBuf::from(std::ffi::OsStr::from_bytes(raw)))
}

/* only utf-8 names are paths off unix */
#[cfg(not(unix))]
pub fn os_path(raw: &[u8]) -> Option<PathBuf> {
    std::str::from_utf8(raw).ok().map(PathBuf::from)
}

/* U+FFFD marks non-utf-8 name; bytes dropped */
pub fn restorable(path: &str) -> bool {
    !path.contains(['\n', '\u{fffd}'])
}

/* names git printed, exactly as bytes */
#[derive(Debug, Default)]
pub struct RawNames {
    seen: HashMap<String, Vec<u8>>,
}

impl RawNames {
    /* Err: two different names would show as one */
    pub fn note(&mut self, bytes: &[u8]) -> Result<(), String> {
        let shown = String::from_utf8_lossy(bytes).into_owned();

        match self.seen.get(&shown) {
            Some(known) if known != bytes => {
                Err("two saved file names look the same once shown".to_owned())
            }
            _ => {
                self.seen.insert(shown, bytes.to_vec());

                Ok(())
            }
        }
    }

    /* hex only for names that are not utf-8 */
    pub fn hex_of(&self, shown: &str) -> Option<String> {
        self.seen
            .get(shown)
            .filter(|bytes| std::str::from_utf8(bytes).is_err())
            .map(|bytes| to_hex(bytes))
    }
}
