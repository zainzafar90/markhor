use super::{require_hash, sha256_bytes, sha256_file, validate_sha256};

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn the_hash_of_known_bytes_is_the_published_sha256() {
    assert_eq!(sha256_bytes(b"abc"), ABC);
}

#[tokio::test]
async fn a_file_hashes_the_same_as_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("abc");

    std::fs::write(&path, b"abc").unwrap();

    assert_eq!(sha256_file(path).await.unwrap(), ABC);
}

#[test]
fn a_changed_file_is_refused_and_an_unsealed_one_from_an_older_sender_passes() {
    assert!(require_hash(ABC, Some(ABC), "the patch").is_ok());
    assert!(require_hash(ABC, None, "the patch").is_ok());

    let wrong = sha256_bytes(b"abd");

    assert!(require_hash(&wrong, Some(ABC), "the patch").is_err());
}

#[test]
fn only_a_lowercase_64_digit_hex_hash_is_accepted() {
    assert!(validate_sha256(ABC).is_ok());

    for hostile in ["", "abc", &ABC.to_uppercase(), &format!("{ABC}0"), "../x"] {
        assert!(validate_sha256(hostile).is_err(), "{hostile}");
    }
}
