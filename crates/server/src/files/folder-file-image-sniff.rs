use markhor_contract::file_image::ImageType;

/* svg prolog must fit here; deeper unsniffed */
const SVG_WINDOW: usize = 4096;
const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/* from bytes only; the file name never counts */
pub fn sniff_image(bytes: &[u8]) -> Option<ImageType> {
    if bytes.starts_with(&PNG) {
        return Some(ImageType::Png);
    }

    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(ImageType::Jpeg);
    }

    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(ImageType::Gif);
    }

    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageType::Webp);
    }

    if bytes.starts_with(&[0, 0, 1, 0]) {
        return Some(ImageType::Ico);
    }

    if is_avif(bytes) {
        return Some(ImageType::Avif);
    }

    is_svg(&bytes[..bytes.len().min(SVG_WINDOW)]).then_some(ImageType::Svg)
}

fn is_avif(bytes: &[u8]) -> bool {
    if bytes.len() < 16 || &bytes[4..8] != b"ftyp" {
        return false;
    }

    let declared = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let end = declared.clamp(16, bytes.len());
    let (major, compatible) = (&bytes[8..12], &bytes[16..end]);
    let is_avif = |brand: &[u8]| brand == b"avif" || brand == b"avis";

    is_avif(major)
        || compatible
            .as_chunks::<4>()
            .0
            .iter()
            .any(|brand| is_avif(brand))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/* offset past doctype's closing bracket, inside any subset */
fn doctype_end(rest: &[u8]) -> Option<usize> {
    let mut depth = 0usize;

    for (at, byte) in rest.iter().enumerate() {
        match byte {
            b'[' => depth += 1,
            b']' => depth = depth.saturating_sub(1),
            b'>' if depth == 0 => return Some(at + 1),
            _ => {}
        }
    }

    None
}

fn is_svg(window: &[u8]) -> bool {
    let mut rest = window.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(window);

    loop {
        rest = rest.trim_ascii_start();

        let skipped = if rest.starts_with(b"<?") {
            find(rest, b"?>").map(|at| at + 2)
        } else if rest.starts_with(b"<!--") {
            find(&rest[4..], b"-->").map(|at| at + 7)
        } else if rest.len() >= 9 && rest[..9].eq_ignore_ascii_case(b"<!DOCTYPE") {
            doctype_end(rest)
        } else {
            return starts_svg_element(rest);
        };

        match skipped {
            Some(at) => rest = &rest[at..],
            None => return false,
        }
    }
}

fn starts_svg_element(rest: &[u8]) -> bool {
    rest.starts_with(b"<svg")
        && rest
            .get(4)
            .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>' || *byte == b'/')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png() -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        bytes.extend_from_slice(&[0; 16]);
        bytes
    }

    fn avif(major: &[u8; 4], compatible: &[u8; 4]) -> Vec<u8> {
        let mut bytes = vec![0, 0, 0, 24];
        bytes.extend_from_slice(b"ftyp");
        bytes.extend_from_slice(major);
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(compatible);
        bytes.extend_from_slice(&[0; 4]);
        bytes
    }

    #[test]
    fn binary_signatures_name_their_type_from_the_bytes() {
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[1, 2, 3, 4]);
        webp.extend_from_slice(b"WEBPVP8 ");

        assert_eq!(sniff_image(&png()), Some(ImageType::Png));
        assert_eq!(
            sniff_image(&[0xFF, 0xD8, 0xFF, 0xE0, 0]),
            Some(ImageType::Jpeg)
        );
        assert_eq!(sniff_image(&[0, 0, 1, 0, 1, 0]), Some(ImageType::Ico));
        assert_eq!(sniff_image(b"GIF87a\x01\x00"), Some(ImageType::Gif));
        assert_eq!(sniff_image(b"GIF89a\x01\x00"), Some(ImageType::Gif));
        assert_eq!(sniff_image(&webp), Some(ImageType::Webp));
        assert_eq!(sniff_image(&avif(b"avif", b"mif1")), Some(ImageType::Avif));
        assert_eq!(sniff_image(&avif(b"avis", b"mif1")), Some(ImageType::Avif));
        assert_eq!(sniff_image(&avif(b"mif1", b"avif")), Some(ImageType::Avif));
    }

    #[test]
    fn heic_wav_and_plain_text_are_not_images() {
        let mut wav = b"RIFF".to_vec();
        wav.extend_from_slice(&[1, 2, 3, 4]);
        wav.extend_from_slice(b"WAVEfmt ");

        assert_eq!(sniff_image(&avif(b"heic", b"mif1")), None);
        assert_eq!(sniff_image(&wav), None);
        assert_eq!(sniff_image(b"hello world"), None);
        assert_eq!(sniff_image(b""), None);
    }

    #[test]
    fn svg_is_found_after_a_bom_prolog_doctype_and_comments() {
        let plain = b"<svg xmlns='http://www.w3.org/2000/svg'/>";
        let long = b"\xEF\xBB\xBF \n<?xml version='1.0'?>\n<!-- a <b> -->\n<!DOCTYPE svg PUBLIC 'x' 'y'>\n<svg/>";

        assert_eq!(sniff_image(plain), Some(ImageType::Svg));
        assert_eq!(sniff_image(long), Some(ImageType::Svg));
        assert_eq!(
            sniff_image(b"<svg><script>alert(1)</script></svg>"),
            Some(ImageType::Svg)
        );
    }

    #[test]
    fn html_and_other_xml_are_not_svg() {
        assert_eq!(sniff_image(b"<html><svg/></html>"), None);
        assert_eq!(sniff_image(b"<?xml version='1.0'?><note/>"), None);
        assert_eq!(sniff_image(b"<svgx/>"), None);
        assert_eq!(sniff_image(b"<!-- never closed <svg/>"), None);
    }
}
