use super::*;
use crate::find::corpus::{queries, texts};
use crate::find::hidden::hides_match;
use crate::find::query::find_words;

fn same_answer(text: &str, words: &[String]) {
    assert_eq!(
        hides_match(&hidden_marks(text), words),
        hides_match(text, words),
        "{words:?} in {text:?}"
    );
}

#[test]
fn stored_marks_answer_hides_match_like_the_whole_reply() {
    let queries = queries();

    for text in texts() {
        for words in &queries {
            same_answer(&text, words);
        }
    }
}

#[test]
fn a_phrase_straddling_a_fence_tag_keeps_its_word() {
    let text = "intro foo\n```ts\nbar\n```\n";

    same_answer(text, &find_words("foo bar"));
    assert!(hides_match(&hidden_marks(text), &find_words("foo bar")));
    assert!(!hides_match(&hidden_marks(text), &find_words("see bar")));
}

#[test]
fn links_and_wide_tags_always_hide() {
    assert_eq!(hidden_marks("see [a](b) then ```ts"), ALWAYS_HIDES);
    assert_eq!(hidden_marks("```é\nx\n```"), ALWAYS_HIDES);
}

#[test]
fn plain_replies_store_nothing_and_fences_store_little() {
    assert_eq!(hidden_marks("just words"), "");

    let reply = format!("{}\n```ts\nlet seq = 1;\n```\n", "word ".repeat(500));

    assert!(hidden_marks(&reply).len() < 30);
    same_answer(&reply, &find_words("word ts"));
}

#[test]
fn wide_text_before_a_fence_keeps_its_phrase_answer() {
    for text in ["Ünï foo\n```ts\nbar", "foo — \n```ts\nbar", "é```ts\nbar"] {
        for query in ["foo bar", "ts", "x bar", "foo"] {
            same_answer(text, &find_words(query));
        }
    }
}
