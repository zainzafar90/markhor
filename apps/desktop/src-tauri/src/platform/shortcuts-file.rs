/* ported from T3 Code (MIT): packages/shared/src/atomicWrite.ts */
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;

pub const SHORTCUTS_FILE: &str = "shortcuts.json";
const MAX_BYTES: usize = 64 * 1024;
const MAX_ENTRIES: usize = 256;

static PARTIALS: AtomicU32 = AtomicU32::new(0);

fn check(text: &str) -> Result<(), String> {
    if text.len() > MAX_BYTES {
        return Err("the shortcuts file is too large".to_owned());
    }

    let parsed: Value =
        serde_json::from_str(text).map_err(|_| "the shortcuts are not valid JSON".to_owned())?;
    let Some(object) = parsed.as_object() else {
        return Err("the shortcuts must be a JSON object".to_owned());
    };
    let entries = object
        .get("bindings")
        .and_then(Value::as_object)
        .map_or(object.len(), |bindings| bindings.len());

    if entries > MAX_ENTRIES {
        return Err("there are too many shortcuts".to_owned());
    }

    Ok(())
}

/* one shell-wide lock for hydrate and write */
static TRANSACTION: Mutex<()> = Mutex::new(());

fn locked() -> MutexGuard<'static, ()> {
    TRANSACTION.lock().unwrap_or_else(PoisonError::into_inner)
}

/* file wins; else seed it from the page's copy */
pub fn hydrate(path: &Path, local: Option<&str>) -> Result<Option<String>, String> {
    let _guard = locked();

    if let Some(text) = read(path)? {
        return Ok(Some(text));
    }

    if let Some(local) = local {
        write_unlocked(path, Some(local))?;
    }

    Ok(local.map(str::to_owned))
}

pub fn read(path: &Path) -> Result<Option<String>, String> {
    let size = match fs::metadata(path) {
        Ok(meta) => meta.len(),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };

    if size > MAX_BYTES as u64 {
        return Err("the shortcuts file is too large".to_owned());
    }

    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;

    check(&text)?;
    Ok(Some(text))
}

/* keep a symlinked file a link */
fn target_of(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/* None removes the file */
pub fn write(path: &Path, text: Option<&str>) -> Result<(), String> {
    let _guard = locked();

    write_unlocked(path, text)
}

fn write_unlocked(path: &Path, text: Option<&str>) -> Result<(), String> {
    let target = target_of(path);
    let Some(text) = text else {
        return match fs::remove_file(&target) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(format!("cannot remove {}: {error}", target.display()))
            }
            _ => Ok(()),
        };
    };

    check(text)?;

    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }

    let partial = target.with_extension(format!(
        "json.{}.{}.new",
        std::process::id(),
        PARTIALS.fetch_add(1, Ordering::Relaxed)
    ));

    fs::write(&partial, text)
        .and_then(|()| fs::rename(&partial, &target))
        .inspect_err(|_| {
            if let Err(error) = fs::remove_file(&partial) {
                log::warn!("cannot remove {}: {error}", partial.display());
            }
        })
        .map_err(|error| format!("cannot write {}: {error}", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("markhor-shortcuts-{name}-{}", std::process::id()))
            .join(SHORTCUTS_FILE)
    }

    #[test]
    fn hydrate_prefers_the_file_then_seeds_it_once() {
        let path = temp("hydrate");
        let first = r#"{"a":"x"}"#;
        let second = r#"{"a":"y"}"#;

        assert_eq!(hydrate(&path, Some(first)), Ok(Some(first.to_owned())));
        assert_eq!(read(&path), Ok(Some(first.to_owned())));
        assert_eq!(hydrate(&path, Some(second)), Ok(Some(first.to_owned())));
        assert_eq!(write(&path, None), Ok(()));
        assert_eq!(hydrate(&path, None), Ok(None));
    }

    #[test]
    fn a_write_lands_whole_and_reads_back() {
        let path = temp("whole");
        let text = r#"{"bindings":{"a":"Mod+k"},"knownActions":["a"]}"#;

        assert_eq!(write(&path, Some(text)), Ok(()));
        assert_eq!(read(&path), Ok(Some(text.to_owned())));
        assert_eq!(write(&path, None), Ok(()));
        assert_eq!(read(&path), Ok(None));
        assert_eq!(write(&path, None), Ok(()));
    }

    #[test]
    fn a_refused_write_leaves_the_old_file() {
        let path = temp("refused");

        assert_eq!(write(&path, Some(r#"{"a":"x"}"#)), Ok(()));
        assert!(write(&path, Some("[1]")).is_err());
        assert!(write(&path, Some("{oops")).is_err());
        assert_eq!(read(&path), Ok(Some(r#"{"a":"x"}"#.to_owned())));
    }

    #[test]
    fn too_many_or_too_large_is_refused() {
        let path = temp("caps");
        let many: Vec<String> = (0..300).map(|i| format!("\"a{i}\":null")).collect();
        let many = format!("{{{}}}", many.join(","));
        let big = format!("{{\"a\":\"{}\"}}", "x".repeat(MAX_BYTES));

        assert!(write(&path, Some(&many)).is_err());
        assert!(write(&path, Some(&big)).is_err());
    }

    #[test]
    fn a_broken_file_reads_as_an_error_not_empty() {
        let path = temp("broken");

        assert_eq!(write(&path, Some("{}")), Ok(()));
        assert!(fs::write(&path, "{oops").is_ok());
        assert!(read(&path).is_err());
    }
}
