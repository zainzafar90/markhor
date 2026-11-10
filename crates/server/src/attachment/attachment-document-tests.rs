use std::io::Write;

use super::*;

fn docx_with(xml: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.docx");
    let mut writer = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());

    writer
        .start_file(
            "word/document.xml",
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
    writer.write_all(xml.as_bytes()).unwrap();
    writer.finish().unwrap();

    (dir, path)
}

#[test]
fn kinds_follow_the_extension() {
    assert_eq!(document_kind("A.DOCX"), Some(DocumentKind::Docx));
    assert_eq!(document_kind("n.ipynb"), Some(DocumentKind::Notebook));
    assert_eq!(document_kind("a.pdf"), None);
    assert_eq!(document_kind("docx"), None);
}

#[test]
fn docx_paragraphs_become_lines_and_deleted_text_is_dropped() {
    let xml = r#"<w:body><w:p><w:pPr><w:pStyle w:val="x"/></w:pPr><w:r><w:t xml:space="preserve">Tom &amp; Jerry </w:t></w:r><w:r><w:delText>gone</w:delText></w:r><w:r><w:t>&#65;&lt;</w:t></w:r></w:p><w:p><w:r><w:t>two</w:t><w:tab/><w:t/><w:br/></w:r></w:p></w:body>"#;

    assert_eq!(docx_text(xml), "Tom & Jerry A<\ntwo\t\n\n");
}

#[test]
fn a_docx_file_reads_and_over_limit_output_is_refused() {
    let (_dir, path) = docx_with("<w:p><w:r><w:t>hello world</w:t></w:r></w:p>");

    assert_eq!(
        read_document(&path, DocumentKind::Docx, 64).unwrap(),
        "hello world\n"
    );
    assert_eq!(
        read_document(&path, DocumentKind::Docx, 4).unwrap_err(),
        TextError::TooLarge { limit: 4 }
    );
}

#[test]
fn a_non_archive_or_missing_part_is_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.docx");

    std::fs::write(&path, b"plain").unwrap();
    assert!(matches!(
        read_document(&path, DocumentKind::Docx, 64),
        Err(TextError::Unreadable(_))
    ));
}

#[test]
fn a_notebook_lists_cells_with_outputs_and_errors() {
    let book = r##"{"cells":[
        {"cell_type":"markdown","source":["# Hi\n","there"]},
        {"cell_type":"code","source":"print(1)","outputs":[
            {"output_type":"stream","text":["1\n"]},
            {"output_type":"execute_result","data":{"text/plain":"2"}},
            {"output_type":"error","ename":"ValueError","evalue":"bad"}]}]}"##;
    let text = notebook_text(book).unwrap();

    assert!(text.starts_with(
        "## Cell 1 (markdown)\n# Hi\nthere\n## Cell 2 (code)\nprint(1)\nOutput:\n1\n2"
    ));
    assert!(text.ends_with("ValueError: bad\n"));
    assert!(matches!(notebook_text("{}"), Err(TextError::Unreadable(_))));
    assert!(matches!(
        notebook_text("nope"),
        Err(TextError::Unreadable(_))
    ));
}

#[test]
fn a_notebook_over_the_cell_cap_is_refused_not_cut() {
    let cells = vec![r#"{"cell_type":"code","source":"x"}"#; MAX_CELLS + 1].join(",");

    assert!(matches!(
        notebook_text(&format!(r#"{{"cells":[{cells}]}}"#)),
        Err(TextError::Unreadable(_))
    ));
}
