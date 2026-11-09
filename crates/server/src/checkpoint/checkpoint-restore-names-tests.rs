use super::*;

const BAD: &[u8] = b"bad-\xff.txt";
const ALSO_BAD: &[u8] = b"bad-\xfe.txt";

#[test]
fn a_stored_name_resolves_to_its_exact_bytes() {
    let mut names = Names::default();

    names.note("bad-\u{fffd}.txt", Some(BAD.to_vec())).unwrap();

    assert_eq!(names.bytes("bad-\u{fffd}.txt"), BAD);
    assert!(names.restorable("bad-\u{fffd}.txt"));
    assert_eq!(names.bytes("src/a.rs"), b"src/a.rs");
    assert!(names.restorable("src/a.rs"));
}

#[test]
fn a_shown_name_without_stored_bytes_is_refused_as_before() {
    let mut names = Names::default();

    names.note("bad-\u{fffd}.txt", None).unwrap();

    assert!(!names.restorable("bad-\u{fffd}.txt"));
    assert!(!Names::default().restorable("bad-\u{fffd}.txt"));
    assert!(!names.restorable("two\nlines"));
}

#[test]
fn two_files_that_look_the_same_once_shown_are_refused() {
    let mut names = Names::default();

    names.note("bad-\u{fffd}.txt", Some(BAD.to_vec())).unwrap();

    assert!(
        names
            .note("bad-\u{fffd}.txt", Some(ALSO_BAD.to_vec()))
            .is_err()
    );
    assert!(names.note("bad-\u{fffd}.txt", None).is_err());
}
