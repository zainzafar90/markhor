#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";

#[test]
fn a_project_without_an_icon_has_none() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(find_icon(dir.path()).unwrap(), None);
}

#[test]
fn the_first_usable_candidate_wins() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir(dir.path().join("public")).unwrap();
    std::fs::write(dir.path().join("public/favicon.svg"), SVG).unwrap();

    let (path, image) = find_icon(dir.path()).unwrap().unwrap();

    assert_eq!(path, "public/favicon.svg");
    assert_eq!(image.bytes, SVG.as_bytes());
}

#[test]
fn a_candidate_that_is_not_an_image_is_skipped() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("favicon.png"), "not a png").unwrap();
    std::fs::write(dir.path().join("favicon.svg"), "not svg either").unwrap();
    std::fs::create_dir(dir.path().join("static")).unwrap();
    std::fs::write(dir.path().join("static/favicon.svg"), SVG).unwrap();

    let (path, _) = find_icon(dir.path()).unwrap().unwrap();

    assert_eq!(path, "static/favicon.svg");
}

#[test]
fn an_icon_grown_past_the_icon_cap_falls_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut big = SVG.as_bytes().to_vec();

    big.resize(usize::try_from(ICON_FILE_MAX_BYTES).unwrap() + 1, b' ');
    std::fs::write(dir.path().join("big.svg"), &big).unwrap();
    std::fs::write(dir.path().join("favicon.svg"), SVG).unwrap();

    let choice = Some(IconChoice::File {
        path: "big.svg".to_owned(),
    });
    let (path, _) = chosen_or_found(dir.path(), choice).unwrap().unwrap();

    assert_eq!(path, "favicon.svg");
    std::fs::remove_file(dir.path().join("favicon.svg")).unwrap();
    assert_eq!(find_icon(dir.path()).unwrap(), None);
}

const ICO: [u8; 6] = [0, 0, 1, 0, 1, 0];

#[test]
fn an_ico_favicon_is_found() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir(dir.path().join("public")).unwrap();
    std::fs::write(dir.path().join("public/favicon.ico"), ICO).unwrap();

    let (path, image) = find_icon(dir.path()).unwrap().unwrap();

    assert_eq!(path, "public/favicon.ico");
    assert_eq!(image.bytes, ICO);
}

#[test]
fn a_vector_or_png_icon_beats_an_ico() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("favicon.ico"), ICO).unwrap();
    std::fs::create_dir(dir.path().join("static")).unwrap();
    std::fs::write(dir.path().join("static/favicon.svg"), SVG).unwrap();

    let (path, _) = find_icon(dir.path()).unwrap().unwrap();

    assert_eq!(path, "static/favicon.svg");
}
