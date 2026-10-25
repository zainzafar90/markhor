/* the bytes decide an image's type, never the client */
pub fn sniff_image(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }

    if head.starts_with(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }

    if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        return Some("image/gif");
    }

    let webp = head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WEBP";

    webp.then_some("image/webp")
}

/* thumbnails are only ever these three */
pub fn sniff_thumbnail(bytes: &[u8]) -> Option<&'static str> {
    sniff_image(bytes).filter(|mime| *mime != "image/gif")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_image_signatures_are_recognised_by_their_bytes() {
        assert_eq!(sniff_image(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(sniff_image(b"\xff\xd8\xff\xe0"), Some("image/jpeg"));
        assert_eq!(sniff_image(b"GIF89a.."), Some("image/gif"));
        assert_eq!(sniff_image(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
    }

    #[test]
    fn svg_html_and_short_files_are_not_images() {
        assert_eq!(
            sniff_image(b"<svg xmlns='http://www.w3.org/2000/svg'>"),
            None
        );
        assert_eq!(sniff_image(b"<!doctype html>"), None);
        assert_eq!(sniff_image(b"RIFF"), None);
        assert_eq!(sniff_image(b""), None);
    }

    #[test]
    fn a_gif_is_not_a_thumbnail() {
        assert_eq!(sniff_thumbnail(b"GIF89a.."), None);
        assert_eq!(sniff_thumbnail(b"\xff\xd8\xff\xe0"), Some("image/jpeg"));
    }
}
