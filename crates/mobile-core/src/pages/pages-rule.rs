use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};

pub const MAX_PAGE_BYTES: u64 = 5 * 1024 * 1024;

pub fn is_page(name: &str, kind: FileCardKind, size: u64) -> bool {
    let lower = name.to_ascii_lowercase();
    let html = lower.ends_with(".html") || lower.ends_with(".htm");

    kind == FileCardKind::File && html && size <= MAX_PAGE_BYTES
}

/* name ends .html or .htm; file kind; at most 5 MiB */
#[uniffi::export]
pub fn file_card_is_page(file: FileCardFile) -> bool {
    is_page(&file.name, file.kind, file.size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_and_htm_files_are_pages() {
        assert!(is_page("index.html", FileCardKind::File, 10));
        assert!(is_page("old.htm", FileCardKind::File, 10));
        assert!(is_page("LOUD.HTML", FileCardKind::File, 10));
    }

    #[test]
    fn other_names_are_not_pages() {
        for name in [
            "notes.md",
            "logo.svg",
            "html",
            "page.html.txt",
            "a.xhtml",
            "",
        ] {
            assert!(!is_page(name, FileCardKind::File, 10), "{name}");
        }
    }

    #[test]
    fn an_image_kind_is_never_a_page() {
        assert!(!is_page("shot.html", FileCardKind::Image, 10));
    }

    #[test]
    fn five_mib_is_the_last_size_that_counts() {
        assert!(is_page("a.html", FileCardKind::File, MAX_PAGE_BYTES));
        assert!(!is_page("a.html", FileCardKind::File, MAX_PAGE_BYTES + 1));
        assert!(is_page("a.html", FileCardKind::File, 0));
    }

    #[test]
    fn the_exported_rule_reads_the_card_entry() {
        let file = FileCardFile {
            path: "out/demo.html".to_owned(),
            name: "demo.html".to_owned(),
            size: 4_096,
            kind: FileCardKind::File,
        };

        assert!(file_card_is_page(file));
    }
}
