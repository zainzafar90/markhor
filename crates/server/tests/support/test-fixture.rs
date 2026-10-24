use std::path::PathBuf;

use serde_json::Value;

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contract/fixtures")
}

pub fn fixture(name: &str) -> Value {
    let path = fixtures_dir().join(format!("{name}.json"));

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/* overwrite server-made values with the fixture's */
pub fn copy_from(target: &mut Value, source: &Value, pointers: &[&str]) {
    for pointer in pointers {
        *target.pointer_mut(pointer).unwrap() = source.pointer(pointer).unwrap().clone();
    }
}

pub fn sorted_keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value.as_object().unwrap().keys().cloned().collect();

    keys.sort();

    keys
}
