use super::*;

#[test]
fn a_local_suffix_is_dropped() {
    assert_eq!(
        clean_machine_name("Zains-MacBook-Pro.local").as_deref(),
        Some("Zains-MacBook-Pro")
    );
    assert_eq!(clean_machine_name("box.LOCAL").as_deref(), Some("box"));
}

#[test]
fn other_names_stay_as_they_are() {
    assert_eq!(clean_machine_name("vps-1").as_deref(), Some("vps-1"));
    assert_eq!(
        clean_machine_name("Zain's Mac").as_deref(),
        Some("Zain's Mac")
    );
}

#[test]
fn unsafe_characters_are_removed() {
    assert_eq!(
        clean_machine_name("<b>mac</b>\n\u{7}").as_deref(),
        Some("bmacb")
    );
}

#[test]
fn the_name_is_capped() {
    let long = "a".repeat(200);

    assert_eq!(clean_machine_name(&long).map(|name| name.len()), Some(40));
}

#[test]
fn nothing_usable_leaves_the_name_out() {
    assert_eq!(clean_machine_name(""), None);
    assert_eq!(clean_machine_name("  .local"), None);
    assert_eq!(clean_machine_name("<>/"), None);
}
