use super::show_output::{read_next_step, read_show_file};
use super::show_row::show_body;
use super::show_test_kit::{NEXT, SHOW, failed_tool, shown, tool};
use crate::ffi::ffi_records_chat::RowBody;
use crate::ffi::ffi_records_show::FileCardKind;

const ONE: &str = r#"[{"path":"shots/a.png","size":123,"kind":"image"}]"#;

#[test]
fn a_good_result_reads_files_and_caption() {
    let block = tool("t1", 1, 1, SHOW, Some(&shown(ONE)));
    let card = read_show_file(&block).unwrap();

    assert_eq!(card.caption.as_deref(), Some("The result"));
    assert_eq!(card.files[0].name, "a.png");
    assert_eq!(card.files[0].kind, FileCardKind::Image);
    assert_eq!(card.files[0].size, 123);
}

#[test]
fn bad_results_stay_ordinary_tool_rows() {
    let many = format!("[{}]", [&ONE[1..ONE.len() - 1]; 5].join(","));
    let cases = [
        tool("a", 1, 1, SHOW, None),
        tool("b", 1, 1, SHOW, Some("not json")),
        tool("c", 1, 1, SHOW, Some(r#"{"files":[]}"#)),
        tool("d", 1, 1, SHOW, Some(&shown(&many))),
        tool(
            "e",
            1,
            1,
            SHOW,
            Some(&shown(r#"[{"path":"/etc/x","size":1,"kind":"file"}]"#)),
        ),
        tool(
            "f",
            1,
            1,
            SHOW,
            Some(&shown(r#"[{"path":"a","size":-1,"kind":"file"}]"#)),
        ),
        tool(
            "g",
            1,
            1,
            SHOW,
            Some(&shown(r#"[{"path":"a","size":1,"kind":"video"}]"#)),
        ),
        failed_tool("h", 1, 1, SHOW, &shown(ONE)),
        tool("i", 1, 1, "Read", Some(&shown(ONE))),
    ];

    for block in &cases {
        assert!(show_body(block).is_none(), "{:?}", block.block_id);
    }
}

#[test]
fn a_cut_output_is_not_trusted() {
    let mut block = tool("t", 1, 1, SHOW, Some(&shown(ONE)));

    if let markhor_contract::block::BlockKind::Tool { blob_id, .. } = &mut block.kind {
        *blob_id = Some(markhor_contract::ids::BlobId("blob".to_owned()));
    }

    assert!(read_show_file(&block).is_none());
}

#[test]
fn a_next_step_needs_text_within_limits() {
    let ok = tool(
        "n",
        1,
        1,
        NEXT,
        Some(r#"{"recap":"Done","question":"Ship?","replies":["Yes","No"]}"#),
    );
    let step = read_next_step(&ok).unwrap();

    assert_eq!(step.replies, ["Yes", "No"]);

    let long = format!(r#"{{"recap":"{}"}}"#, "x".repeat(301));
    let bad = [
        r#"{"recap":"Done","replies":["Yes"]}"#,
        r#"{"recap":"Done","question":"Q","replies":["a","b","c"]}"#,
        r#"{"recap":"  "}"#,
        r#"{"question":"Q"}"#,
        long.as_str(),
    ];

    for text in bad {
        assert!(
            read_next_step(&tool("n", 1, 1, NEXT, Some(text))).is_none(),
            "{text}"
        );
    }
}

#[test]
fn a_next_step_row_shows_the_question_else_the_recap() {
    let with = tool(
        "n",
        1,
        1,
        NEXT,
        Some(r#"{"recap":"Done","question":"Ship?"}"#),
    );
    let without = tool("m", 1, 1, NEXT, Some(r#"{"recap":"Done"}"#));

    assert_eq!(
        show_body(&with),
        Some(RowBody::NextStep {
            text: "Ship?".into()
        })
    );
    assert_eq!(
        show_body(&without),
        Some(RowBody::NextStep {
            text: "Done".into()
        })
    );
}
