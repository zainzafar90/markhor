use super::*;

const PNG: &[u8] = &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', 0, 0];

fn is_page(text: &str) -> bool {
    page_text(text.as_bytes()).is_some()
}

#[test]
fn only_html_and_htm_names_are_pages() {
    for good in ["index.html", "a/b/Game.HTM", "x.htm"] {
        assert!(has_page_name(Path::new(good)), "{good}");
    }

    for bad in [
        "index.svg",
        "page.md",
        "html",
        "a.html.txt",
        "a.xhtml",
        ".html",
    ] {
        assert!(!has_page_name(Path::new(bad)), "{bad}");
    }
}

#[test]
fn markup_after_a_bom_whitespace_and_comments_is_a_page() {
    for good in [
        "<!DOCTYPE html><html></html>",
        "<!doctype html>",
        "\u{feff}  \n<html lang=\"en\">",
        "<!-- built by the agent -->\n<!-- two --><head>",
        "<body>hi</body>",
        "<div>fragment</div>",
        "<svg viewBox=\"0 0 1 1\"></svg>",
    ] {
        assert!(is_page(good), "{good:?}");
    }
}

#[test]
fn text_binary_and_other_markup_are_not_pages() {
    for bad in [
        "",
        "   ",
        "hello <html>",
        "<?xml version=\"1.0\"?><html>",
        "<!-- never closed <html>",
        "<!DOCTYPE svg><svg>",
        "< html>",
        "<1>",
        "{\"json\": true}",
        "<html>\u{0}</html>",
    ] {
        assert!(!is_page(bad), "{bad:?}");
    }

    assert!(page_text(PNG).is_none());
    assert!(page_text(b"GIF89a<html>").is_none());
    assert!(page_text(&[b'<', b'h', 0xff, 0xfe]).is_none());
}

#[test]
fn the_title_is_the_first_one_trimmed_decoded_and_cut() {
    let long = "x".repeat(300);

    assert_eq!(
        page_title("<title>\n  Solar   system &amp; moons </title><title>Two</title>"),
        Some("Solar system & moons".to_owned())
    );
    assert_eq!(
        page_title("<TITLE lang=\"en\">Big</TITLE>"),
        Some("Big".to_owned())
    );
    assert_eq!(
        page_title(&format!("<title>{long}</title>")).map(|t| t.chars().count()),
        Some(120)
    );
    assert_eq!(
        page_title("<titles>No</titles><title>Yes</title>"),
        Some("Yes".to_owned())
    );
}

#[test]
fn a_missing_empty_late_or_unclosed_title_is_none() {
    let late = format!("<html>{}<title>Late</title>", " ".repeat(70 * 1024));

    assert_eq!(page_title("<html><body>no title</body>"), None);
    assert_eq!(page_title("<title>   </title>"), None);
    assert_eq!(page_title("<title>never closed"), None);
    assert_eq!(page_title(&late), None);
    assert_eq!(page_title("<title>a\u{7}b</title>"), Some("ab".to_owned()));
}

#[test]
fn the_title_window_never_splits_a_character() {
    let text = format!("<title>{}</title>", "é".repeat(40 * 1024));

    assert_eq!(page_title(&text), None);
    assert_eq!(scan_window(&text).len() % 2, 1);
}
