use super::codecolour_kind::{CodeKind, CodeSpan};
use CodeKind::{Added, Comment, Keyword, Number, Removed};

const STR: CodeKind = CodeKind::String;
use super::codecolour_spans::{MAX_CODE_CHARS, colour_spans};

fn kinds(text: &str, lang: &str) -> Vec<(std::string::String, CodeKind)> {
    let units: Vec<u16> = text.encode_utf16().collect();

    colour_spans(text, Some(lang))
        .iter()
        .map(|s| {
            let part =
                std::string::String::from_utf16_lossy(&units[s.start as usize..s.end as usize]);

            (part, s.kind)
        })
        .collect()
}

fn pair(text: &str, kind: CodeKind) -> (std::string::String, CodeKind) {
    (text.to_owned(), kind)
}

#[test]
fn rust_has_keywords_strings_comments_numbers() {
    let got = kinds("let x = 42; // hi\nlet s = \"a\\\"b\";", "rust");

    assert_eq!(
        got,
        vec![
            pair("let", Keyword),
            pair("42", Number),
            pair("// hi", Comment),
            pair("let", Keyword),
            pair("\"a\\\"b\"", STR),
        ]
    );
}

#[test]
fn ts_template_and_block_comment() {
    let got = kinds("/* c */ const a = `x\ny`;", "TS");

    assert_eq!(
        got,
        vec![
            pair("/* c */", Comment),
            pair("const", Keyword),
            pair("`x\ny`", STR)
        ]
    );
}

#[test]
fn python_triple_quote_and_hash() {
    let got = kinds("def f():\n    \"\"\"doc\nmore\"\"\"  # end", "py");

    assert_eq!(
        got,
        vec![
            pair("def", Keyword),
            pair("\"\"\"doc\nmore\"\"\"", STR),
            pair("# end", Comment),
        ]
    );
}

#[test]
fn swift_kotlin_go_json_bash_have_rules() {
    assert_eq!(kinds("func a() {}", "swift"), vec![pair("func", Keyword)]);
    assert_eq!(kinds("val n = 1", "kt")[0], pair("val", Keyword));
    assert_eq!(kinds("go f()", "go"), vec![pair("go", Keyword)]);
    assert_eq!(
        kinds("{\"a\": true, \"b\": 1.5}", "json"),
        vec![
            pair("\"a\"", STR),
            pair("true", Keyword),
            pair("\"b\"", STR),
            pair("1.5", Number)
        ]
    );
    assert_eq!(
        kinds("if [ -f x ]; then # go\nfi", "sh"),
        vec![
            pair("if", Keyword),
            pair("then", Keyword),
            pair("# go", Comment),
            pair("fi", Keyword)
        ]
    );
}

#[test]
fn diff_marks_added_and_removed_lines() {
    let got = kinds("--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n ctx", "diff");

    assert_eq!(
        got,
        vec![
            pair("@@ -1 +1 @@", Keyword),
            pair("-old", Removed),
            pair("+new", Added),
        ]
    );
}

#[test]
fn unknown_or_missing_language_is_plain() {
    assert!(colour_spans("let x = 1", Some("cobol")).is_empty());
    assert!(colour_spans("let x = 1", None).is_empty());
}

#[test]
fn unterminated_string_stops_at_line_end() {
    let got = kinds("a = \"open\nlet", "swift");

    assert_eq!(got, vec![pair("\"open", STR), pair("let", Keyword)]);
}

#[test]
fn unterminated_comment_runs_to_the_end() {
    assert_eq!(
        kinds("x /* open\nlet", "rust"),
        vec![pair("/* open\nlet", Comment)]
    );
    assert_eq!(kinds("\"\"\"open", "python"), vec![pair("\"\"\"open", STR)]);
    assert_eq!(kinds("a \\", "rust"), Vec::new());
    assert_eq!(kinds("\"x\\", "rust"), vec![pair("\"x\\", STR)]);
}

#[test]
fn offsets_count_utf16_units() {
    let spans = colour_spans("// 😀é\nlet", Some("rust"));

    /* emoji is two units: comment spans 0..6, let starts at 7 */
    assert_eq!(
        spans,
        vec![
            CodeSpan {
                start: 0,
                end: 6,
                kind: Comment
            },
            CodeSpan {
                start: 7,
                end: 10,
                kind: Keyword
            },
        ]
    );
}

#[test]
fn non_ascii_identifiers_and_strings_stay_whole() {
    let got = kinds("let 変数 = \"日本語😀\";", "rust");

    assert_eq!(got, vec![pair("let", Keyword), pair("\"日本語😀\"", STR)]);
}

#[test]
fn input_over_the_caps_is_plain() {
    let long_line = format!("let {}", "a".repeat(MAX_CODE_CHARS));
    let many_lines = "let\n".repeat(4_001);

    assert!(colour_spans(&long_line, Some("rust")).is_empty());
    assert!(colour_spans(&many_lines, Some("rust")).is_empty());
    assert!(!colour_spans(&"let\n".repeat(4_000), Some("rust")).is_empty());
}

#[test]
fn digits_inside_identifiers_are_not_numbers() {
    assert_eq!(kinds("x1 = 0xFF", "rust"), vec![pair("0xFF", Number)]);
}
