use super::*;

#[test]
fn a_definition_that_arrives_late_resolves_earlier_references() {
    let doc = "[x][id]\n\nNext\n\n[id]: https://example.test";
    let mut stream = RichStream::default();

    for end in (0..=doc.len()).filter(|at| doc.is_char_boundary(*at)) {
        assert_eq!(
            stream.render(&doc[..end], true),
            render(&doc[..end], true),
            "{:?}",
            &doc[..end]
        );
    }

    assert_eq!(stream.render(doc, false), render(doc, false));
}

#[test]
fn a_definition_nested_in_a_container_resolves_earlier_references() {
    for tail in [
        "> [id]: https://example.test",
        "- [id]: https://example.test",
    ] {
        let doc = format!("[x][id]\n\nNext\n\n{tail}");
        let mut stream = RichStream::default();

        for end in (0..=doc.len()).filter(|at| doc.is_char_boundary(*at)) {
            assert_eq!(
                stream.render(&doc[..end], true),
                render(&doc[..end], true),
                "{:?}",
                &doc[..end]
            );
        }
    }
}
