use super::*;

fn folded(parts: &[&str]) -> String {
    let mut text = String::new();

    for part in parts {
        fold_progress(&mut text, part);
    }

    text
}

#[test]
fn progress_lines_give_way_to_the_next_line() {
    assert_eq!(folded(&["50%\r60%\r70%\ndone\n"]), "70%\ndone\n");
    assert_eq!(folded(&["50%\r", "60%\r"]), "60%\r");
}

#[test]
fn a_crlf_is_one_break_even_when_split() {
    assert_eq!(folded(&["a\r\nb\n"]), "a\nb\n");
    assert_eq!(folded(&["a\r", "\nb\n"]), "a\nb\n");
}

#[test]
fn masking_keeps_the_line_ends() {
    assert_eq!(masked("api_key=SECRETVALUE\r"), "api_key=[redacted]\r");
}
