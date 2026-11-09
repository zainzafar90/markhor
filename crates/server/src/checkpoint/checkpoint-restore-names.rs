use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

use crate::checkpoint::name_bytes::restorable;

/* shown names that stand for exact non-utf-8 bytes */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    raw: HashMap<String, Vec<u8>>,
}

impl Names {
    /* Err: one shown name stands for two different files */
    pub fn note(&mut self, shown: &str, bytes: Option<Vec<u8>>) -> Result<(), String> {
        if !shown.contains('\u{fffd}') {
            return Ok(());
        }

        let bytes = bytes.unwrap_or_else(|| shown.as_bytes().to_vec());

        match self.raw.get(shown) {
            Some(known) if *known != bytes => {
                Err("two saved file names look the same once shown".to_owned())
            }
            _ => {
                self.raw.insert(shown.to_owned(), bytes);

                Ok(())
            }
        }
    }

    /* exact bytes of the file; the shown text when valid */
    pub fn bytes<'a>(&'a self, shown: &'a str) -> &'a [u8] {
        self.raw.get(shown).map_or(shown.as_bytes(), Vec::as_slice)
    }

    pub fn os<'a>(&'a self, shown: &'a str) -> &'a OsStr {
        OsStr::from_bytes(self.bytes(shown))
    }

    /* stored bytes differ from the shown text */
    pub fn is_raw(&self, shown: &str) -> bool {
        self.raw
            .get(shown)
            .is_some_and(|bytes| bytes.as_slice() != shown.as_bytes())
    }

    /* names a restore can put back */
    pub fn restorable(&self, shown: &str) -> bool {
        restorable(shown) || (!shown.contains('\n') && self.is_raw(shown))
    }

    /* only names that need bytes, for the restore log */
    pub fn raw_of(&self, shown: &str) -> Option<&[u8]> {
        self.raw
            .get(shown)
            .filter(|bytes| bytes.as_slice() != shown.as_bytes())
            .map(Vec::as_slice)
    }
}

#[cfg(test)]
#[path = "checkpoint-restore-names-tests.rs"]
mod tests;
