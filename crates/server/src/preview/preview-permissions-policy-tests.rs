use super::*;

const DENIAL: &str = "camera=(), microphone=(), display-capture=()";

#[test]
fn unrelated_directives_survive_and_capture_ones_are_replaced() {
    assert_eq!(
        with_no_capture(&["geolocation=(), microphone=*", "payment=(self)"]),
        format!("geolocation=(), payment=(self), {DENIAL}")
    );
}

#[test]
fn a_comma_inside_parentheses_or_quotes_does_not_split_a_member() {
    assert_eq!(
        with_no_capture(&[r#"geolocation=(self "https://a.example,b"), camera=*"#]),
        format!(r#"geolocation=(self "https://a.example,b"), {DENIAL}"#)
    );
}

#[test]
fn a_valid_escape_inside_a_string_keeps_the_policy_and_does_not_end_the_string() {
    for good in [r#"geolocation=("a\"b, c")"#, r#"geolocation=("a\\")"#] {
        assert_eq!(
            with_no_capture(&[good]),
            format!("{good}, {DENIAL}"),
            "{good}"
        );
    }
}

#[test]
fn no_upstream_header_gives_just_the_capture_denial() {
    assert_eq!(with_no_capture(&[]), DENIAL);
}

#[test]
fn a_policy_that_does_not_parse_is_dropped_so_the_denial_stays_valid() {
    for bad in [
        "geolocation=(",
        "geolocation=)",
        r#"geolocation=("a"#,
        "Camera=*",
        "geolocation",
        "geolocation=(self))",
        "=()",
        "payment=(self), , x y=()",
        "x=(self \"a\"b)",
        r#"geolocation=("a\q")"#,
        r#"geolocation=("a\")"#,
        "geolocation=(\"a\u{7f}\")",
    ] {
        assert_eq!(with_no_capture(&[bad]), DENIAL, "{bad}");
    }
}

#[test]
fn one_bad_header_drops_every_upstream_directive_not_just_itself() {
    assert_eq!(
        with_no_capture(&["payment=(self)", "geolocation=("]),
        DENIAL
    );
}
