use base64ct::{Base64, Encoding};
use serde_json::json;
use uuid::Uuid;

use super::chat_live_image::decode_image;
use crate::ffi::ffi_error::CoreError;

fn body(bytes: &[u8]) -> Vec<u8> {
    json!({
        "environment_id": Uuid::from_u128(1), "root_id": null, "path": "a.png",
        "size": bytes.len(), "media_type": "png", "data": Base64::encode_string(bytes),
    })
    .to_string()
    .into_bytes()
}

#[test]
fn a_reply_decodes_to_the_image_bytes() {
    assert_eq!(decode_image(&body(&[1, 2, 3, 4])).unwrap(), [1, 2, 3, 4]);
}

#[test]
fn an_image_over_eight_mebibytes_is_refused() {
    let big = vec![0u8; 8 * 1024 * 1024 + 1];

    assert!(matches!(
        decode_image(&body(&big)),
        Err(CoreError::Invalid { .. })
    ));
}

#[test]
fn a_reply_that_is_not_an_image_json_is_a_typed_error() {
    assert!(matches!(
        decode_image(b"<html>"),
        Err(CoreError::Invalid { .. })
    ));
}

#[test]
fn the_body_of_an_image_at_the_cap_fits_the_fetch_cap() {
    let at_cap = body(&vec![0u8; 8 * 1024 * 1024]);

    assert!((at_cap.len() as u64) < super::chat_live_image::BODY_CAP);
}
