use markhor_contract::attachment::{AttachmentKind, NewAttachment};
use markhor_contract::ids::AttachmentId;

use super::validate_new;

fn image(size: u64) -> NewAttachment {
    NewAttachment {
        attachment_id: AttachmentId::new_v7(),
        name: "shot.png".to_owned(),
        mime: "image/png".to_owned(),
        kind: AttachmentKind::Image,
        size,
        width: Some(1440),
        height: Some(900),
        thumbnail: None,
    }
}

#[test]
fn an_image_over_ten_mib_is_refused_with_its_size() {
    let error = validate_new(&image(11 * 1024 * 1024)).unwrap_err();

    assert!(error.to_string().contains("limit is 10 MiB"), "{error}");
    assert!(validate_new(&image(10 * 1024 * 1024)).is_ok());
}

#[test]
fn a_file_may_be_bigger_than_an_image_but_not_over_twenty_five_mib() {
    let file = |size| NewAttachment {
        kind: AttachmentKind::File,
        mime: "application/pdf".to_owned(),
        ..image(size)
    };

    assert!(validate_new(&file(20 * 1024 * 1024)).is_ok());
    assert!(validate_new(&file(26 * 1024 * 1024)).is_err());
}

#[test]
fn svg_and_heic_cannot_be_inline_images() {
    for mime in ["image/svg+xml", "image/heic"] {
        let body = NewAttachment {
            mime: mime.to_owned(),
            ..image(10)
        };

        assert!(validate_new(&body).is_err(), "{mime}");
    }
}

#[test]
fn empty_names_control_characters_and_empty_files_are_refused() {
    let named = |name: &str| NewAttachment {
        name: name.to_owned(),
        ..image(10)
    };

    assert!(validate_new(&named("")).is_err());
    assert!(validate_new(&named("a\nb.png")).is_err());
    assert!(validate_new(&image(0)).is_err());
}

#[test]
fn a_thumbnail_must_be_a_small_real_image() {
    let with = |thumbnail: &str| NewAttachment {
        thumbnail: Some(thumbnail.to_owned()),
        ..image(10)
    };

    assert_eq!(
        validate_new(&with("/9j/4A==")).unwrap().unwrap(),
        b"\xff\xd8\xff\xe0"
    );
    assert!(validate_new(&with("PHN2Zz4=")).is_err(), "svg text");
    assert!(validate_new(&with("not base64!")).is_err());
}
