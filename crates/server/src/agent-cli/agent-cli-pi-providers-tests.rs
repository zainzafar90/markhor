use super::{listed_provider_names, providers_to_check};

const TABLE: &str = "provider    model      context\nmoonshotai  kimi-k2.6  262.1K\nradius      a          1.0M\nradius      b          1.0M\n";

#[test]
fn reads_each_provider_once_and_skips_the_header() {
    assert_eq!(listed_provider_names(TABLE), ["moonshotai", "radius"]);
}

#[test]
fn drops_unsafe_names() {
    let text = "provider\n--flag x\n;rm x\nok-1.2_x y\n";

    assert_eq!(listed_provider_names(text), ["ok-1.2_x"]);
}

#[test]
fn empty_or_noise_gives_nothing() {
    assert!(listed_provider_names("").is_empty());
    assert!(listed_provider_names("provider  model\n").is_empty());
}

#[test]
fn caps_how_many_it_keeps() {
    let rows: Vec<String> = (0..40).map(|i| format!("p{i:02} m")).collect();
    let text = format!("provider model\n{}\n", rows.join("\n"));

    assert_eq!(listed_provider_names(&text).len(), 16);
}

#[test]
fn keeps_the_fixed_list_first_without_duplicates() {
    let all = providers_to_check(Some("provider model\nopenai a\nradius b\n"));

    assert_eq!(all.iter().filter(|name| *name == "openai").count(), 1);
    assert_eq!(all.last().map(String::as_str), Some("radius"));
    assert_eq!(providers_to_check(None).len(), 5);
}
