#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

#[test]
fn media_types_come_from_the_extension_only() {
    assert_eq!(media_type("a/b.MP3").unwrap(), "audio/mpeg");
    assert_eq!(media_type("clip.webm").unwrap(), "video/webm");
    assert_eq!(media_type("Fonts/A.WOFF2").unwrap(), "font/woff2");
    assert_eq!(media_type("a.ttf").unwrap(), "font/ttf");
    assert_eq!(media_type("a/Doc.PDF").unwrap(), "application/pdf");
    assert!(media_type("b.docx").unwrap().contains("wordprocessingml"));
    assert!(media_type("b.xlsx").unwrap().contains("spreadsheetml"));
    assert!(media_type("b.pptx").unwrap().contains("presentationml"));
    assert_eq!(
        media_type("notes.txt").unwrap_err().code(),
        ErrorCode::Unsupported
    );
    assert_eq!(
        media_type("mp3").unwrap_err().code(),
        ErrorCode::Unsupported
    );
}

#[test]
fn no_range_or_a_strange_one_asks_for_the_whole_file() {
    assert_eq!(window(None, 100), Window::Whole);
    assert_eq!(window(Some("items=0-5"), 100), Window::Whole);
    assert_eq!(window(Some("bytes=0-5,10-20"), 100), Window::Whole);
    assert_eq!(window(Some("bytes=x-y"), 100), Window::Whole);
}

#[test]
fn ranges_are_inclusive_and_clamped_to_the_file() {
    assert_eq!(
        window(Some("bytes=0-9"), 100),
        Window::Part { start: 0, end: 9 }
    );
    assert_eq!(
        window(Some("bytes=90-"), 100),
        Window::Part { start: 90, end: 99 }
    );
    assert_eq!(
        window(Some("bytes=50-500"), 100),
        Window::Part { start: 50, end: 99 }
    );
    assert_eq!(
        window(Some("bytes=-10"), 100),
        Window::Part { start: 90, end: 99 }
    );
    assert_eq!(
        window(Some("bytes=-500"), 100),
        Window::Part { start: 0, end: 99 }
    );
}

#[test]
fn a_start_past_the_end_is_unsatisfiable() {
    assert_eq!(window(Some("bytes=100-"), 100), Window::Unsatisfiable);
    assert_eq!(window(Some("bytes=9-3"), 100), Window::Unsatisfiable);
    assert_eq!(window(Some("bytes=0-0"), 0), Window::Unsatisfiable);
}

#[test]
fn one_ranged_reply_is_capped() {
    let size = RANGE_CAP_BYTES * 3;

    assert_eq!(
        window(Some("bytes=0-"), size),
        Window::Part {
            start: 0,
            end: RANGE_CAP_BYTES - 1
        }
    );
}
