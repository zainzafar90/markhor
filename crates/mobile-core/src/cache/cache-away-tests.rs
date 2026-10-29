use super::*;

#[test]
fn the_time_is_read_once_for_its_own_server() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    save(path, "https://a.test", 42).unwrap();
    assert_eq!(take(path, "https://b.test").unwrap(), None);
    save(path, "https://a.test", 42).unwrap();
    assert_eq!(take(path, "https://a.test").unwrap(), Some(42));
    assert_eq!(take(path, "https://a.test").unwrap(), None);
}
