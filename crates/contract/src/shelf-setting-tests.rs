use super::*;

#[test]
fn every_choice_round_trips_through_its_text() {
    for after in [
        ShelveAfter::Day,
        ShelveAfter::ThreeDays,
        ShelveAfter::Week,
        ShelveAfter::Fortnight,
        ShelveAfter::Never,
    ] {
        assert_eq!(ShelveAfter::parse(after.as_str()), Some(after));
        assert_eq!(
            serde_json::to_value(after).unwrap(),
            serde_json::json!(after.as_str())
        );
    }
}

#[test]
fn unknown_text_is_refused() {
    assert_eq!(ShelveAfter::parse("5"), None);
    assert!(serde_json::from_str::<ShelfSetting>(r#"{"after":"5","keep_open_prs":true}"#).is_err());
}

#[test]
fn the_default_is_three_days_with_open_prs_kept() {
    let setting = ShelfSetting::default();

    assert_eq!(setting.after, ShelveAfter::ThreeDays);
    assert!(setting.keep_open_prs);
}
