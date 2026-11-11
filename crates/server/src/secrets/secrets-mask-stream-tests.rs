use super::SecretMask;

const SECRET: &str = "sk-live-0123456789";

fn stream(mask: &mut SecretMask, chunks: &[&str]) -> String {
    let mut out = String::new();

    for chunk in chunks {
        out.push_str(&mask.push_text(chunk));
    }

    out.push_str(&mask.finish_text());

    out
}

#[test]
fn a_secret_split_across_chunks_never_shows_its_first_part() {
    let mut mask = SecretMask::new(&[SECRET.to_owned()], 1);

    assert_eq!(mask.push_text("token sk-live-01"), "token ");
    assert_eq!(mask.push_text("23456789 done"), "*** done");
    assert_eq!(mask.finish_text(), "");
}

#[test]
fn every_split_point_hides_the_whole_secret() {
    let text = format!("a {SECRET} b {SECRET}");

    for cut in 0..=text.len() {
        let mut mask = SecretMask::new(&[SECRET.to_owned()], 1);
        let out = stream(&mut mask, &[&text[..cut], &text[cut..]]);

        assert_eq!(out, "a *** b ***", "cut {cut}");
    }
}

#[test]
fn a_held_prefix_that_turns_out_harmless_is_sent_unchanged() {
    let mut mask = SecretMask::new(&[SECRET.to_owned()], 1);

    assert_eq!(
        stream(&mut mask, &["see sk-", "lite", " sk"]),
        "see sk-lite sk"
    );
}

#[test]
fn a_short_hold_sends_a_few_bytes_and_masks_the_rest() {
    let mut mask = SecretMask::new(&[SECRET.to_owned()], 4);

    assert_eq!(mask.push_text("$ s"), "$ s");
    assert_eq!(mask.push_text("k-live-0123456789\n"), "***\n");

    let mut mask = SecretMask::new(&[SECRET.to_owned()], 4);

    assert_eq!(mask.push_text("$ sk-l"), "$ ");
    assert_eq!(mask.push_text("ive-0123456789\n"), "***\n");
}

#[test]
fn a_secret_inside_a_held_prefix_of_another_is_masked() {
    let values = ["xy".to_owned(), "axyb".to_owned()];
    let mut mask = SecretMask::new(&values, 1);

    assert_eq!(stream(&mut mask, &["1 axy"]), "1 a***");
}

#[test]
fn no_secrets_passes_bytes_through_and_debug_hides_values() {
    let mut none = SecretMask::new(&[String::new()], 1);
    let some = SecretMask::new(&[SECRET.to_owned()], 1);

    assert_eq!(none.push(b"sk-"), b"sk-");
    assert_eq!(some.whole(&format!("x{SECRET}")), "x***");
    assert!(!format!("{some:?}").contains("sk-"));
}

#[test]
fn a_secret_that_prefixes_another_never_leaks_the_longer_tail() {
    let values = ["sk-1".to_owned(), "sk-1234".to_owned()];
    let text = "a sk-1234 b sk-1 c sk-12x";

    for cut in 0..=text.len() {
        let mut mask = SecretMask::new(&values, 1);
        let out = stream(&mut mask, &[&text[..cut], &text[cut..]]);

        assert_eq!(out, "a *** b *** c ***2x", "cut {cut}");

        let mut mask = SecretMask::new(&values, 4);
        let out = stream(&mut mask, &[&text[..cut], &text[cut..]]);

        assert!(!out.contains("234"), "cut {cut} hold 4: {out}");
    }

    let mut mask = SecretMask::new(&values, 1);
    let bytes: Vec<String> = text.chars().map(String::from).collect();
    let refs: Vec<&str> = bytes.iter().map(String::as_str).collect();

    assert_eq!(stream(&mut mask, &refs), "a *** b *** c ***2x");
}

#[test]
fn secrets_overlapping_at_other_offsets_are_both_masked() {
    let values = ["abcdef".to_owned(), "defghijkl".to_owned()];
    let text = "x abcdefghijkl y";

    for cut in 0..=text.len() {
        let mut mask = SecretMask::new(&values, 1);

        assert_eq!(stream(&mut mask, &[&text[..cut], &text[cut..]]), "x *** y");
    }
}
