use super::*;
use crate::files::real_tempdir::real_tempdir;
use markhor_contract::file_image::IMAGE_READ_CAP_BYTES;

const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

fn reason(result: Result<ShownFile, McpFailure>) -> String {
    result.unwrap_err().reason().to_owned()
}

#[test]
fn an_image_and_a_text_file_are_told_apart_by_their_bytes() {
    let dir = real_tempdir();

    std::fs::write(dir.path().join("photo.txt"), PNG).unwrap();
    std::fs::write(dir.path().join("fake.png"), "just words").unwrap();

    let photo = inspect(dir.path(), "photo.txt").unwrap();
    let fake = inspect(dir.path(), "fake.png").unwrap();

    assert_eq!((photo.kind, photo.size), (ShownKind::Image, 12));
    assert_eq!((fake.kind, fake.size), (ShownKind::File, 10));
}

#[test]
fn an_image_over_the_route_cap_is_a_plain_file() {
    let dir = real_tempdir();
    let cap = usize::try_from(IMAGE_READ_CAP_BYTES).unwrap();
    let mut bytes = PNG.to_vec();

    bytes.resize(cap, 0);
    std::fs::write(dir.path().join("exact.png"), &bytes).unwrap();
    bytes.push(0);
    std::fs::write(dir.path().join("over.png"), &bytes).unwrap();

    assert_eq!(
        inspect(dir.path(), "exact.png").unwrap().kind,
        ShownKind::Image
    );
    assert_eq!(
        inspect(dir.path(), "over.png").unwrap().kind,
        ShownKind::File
    );
}

#[test]
fn an_absolute_path_inside_the_folder_is_made_relative() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("out")).unwrap();
    std::fs::write(dir.path().join("out/a.txt"), "a").unwrap();

    let given = dir.path().join("out/a.txt");
    let shown = inspect(dir.path(), given.to_str().unwrap()).unwrap();

    assert_eq!(shown.path, "out/a.txt");
}

#[test]
fn an_absolute_path_outside_the_folder_names_the_path_and_the_fix() {
    let dir = real_tempdir();
    let message = reason(inspect(dir.path(), "/tmp/shot.png"));

    assert_eq!(
        message,
        "`/tmp/shot.png` is outside this chat's folder. Save or copy the real file inside the project and call show_file again."
    );
}

#[test]
fn dot_dot_a_directory_and_a_missing_file_are_refused_by_name() {
    let dir = real_tempdir();

    std::fs::create_dir(dir.path().join("pics")).unwrap();

    assert!(reason(inspect(dir.path(), "../x.png")).starts_with("`../x.png` is not a plain file"));
    assert_eq!(
        reason(inspect(dir.path(), "pics")),
        "`pics`: that path is not a regular file"
    );
    assert_eq!(
        reason(inspect(dir.path(), "gone.png")),
        "`gone.png`: no file at that path"
    );
}

#[test]
fn a_symlink_out_of_the_folder_is_refused_without_its_contents() {
    let outside = tempfile::tempdir().unwrap();
    let dir = real_tempdir();

    std::fs::write(outside.path().join("secret.txt"), "top secret text").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("secret.txt"),
        dir.path().join("link.txt"),
    )
    .unwrap();

    let message = reason(inspect(dir.path(), "link.txt"));

    assert!(message.starts_with("`link.txt` is outside this chat's folder"));
    assert!(!message.contains("top secret"));
}

#[test]
fn control_characters_and_long_names_are_cleaned_out_of_messages() {
    let dir = real_tempdir();
    let message = reason(inspect(dir.path(), &format!("a\nb{}", "x".repeat(300))));

    assert!(!message.contains('\n'));
    assert!(message.len() < 300);
}
