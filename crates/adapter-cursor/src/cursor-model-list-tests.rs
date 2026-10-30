use super::*;

const LIVE: &str = include_str!("../tests/fixtures/list-models.txt");

#[test]
fn the_live_listing_gives_ids_labels_and_one_default() {
    let models = parse_models(LIVE);
    let defaults: Vec<&str> = models
        .iter()
        .filter(|model| model.is_default)
        .map(|model| model.id.as_str())
        .collect();

    assert_eq!(defaults, ["auto"]);
    assert_eq!(models[0].label, "Auto");
    assert_eq!(models[1].id, "gpt-5.3-codex-low");
    assert_eq!(models[1].label, "Codex 5.3 Low");
    assert!(models.iter().all(|model| model.efforts.is_none()));
}

#[test]
fn zero_width_marks_and_doubled_spaces_leave_a_plain_label() {
    let models = parse_models("grok-4.7-low-fast - Grok 4.7  Low Fast\u{200b}\u{200b}\n");

    assert_eq!(models[0].label, "Grok 4.7 Low Fast");
}

#[test]
fn headings_prose_and_unsafe_ids_are_not_models() {
    let text = "Available models\n\nTip: use it - now\n--evil - Bad\n - Empty\nok - \n";
    let models = parse_models(text);

    assert_eq!(models.len(), 1);
    assert_eq!(models[0].id, "ok");
    assert_eq!(models[0].label, "ok");
}
