use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;

static CURRENT: OnceLock<String> = OnceLock::new();

/* fnv-1a: stable across builds, unlike DefaultHasher */
pub fn namespace_of(data_dir: &Path) -> String {
    let hash = data_dir
        .as_os_str()
        .as_bytes()
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });

    format!("{hash:016x}")
}

/* first call wins; call once the data folder is locked */
pub fn use_data_dir(data_dir: &Path) {
    CURRENT.get_or_init(|| namespace_of(data_dir));
}

pub fn namespace() -> &'static str {
    CURRENT.get().map_or("local", String::as_str)
}
