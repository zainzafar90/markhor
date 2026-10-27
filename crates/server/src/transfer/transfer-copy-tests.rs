use super::after_page;

#[test]
fn a_repeated_cursor_is_refused_instead_of_looping() {
    assert!(after_page(250, Some(250), 250, 1000).is_err());
    assert!(after_page(250, Some(100), 250, 1000).is_err());
    assert_eq!(after_page(250, Some(500), 500, 1000).unwrap(), Some(500));
}

#[test]
fn more_blocks_than_the_manifest_lists_is_refused() {
    assert!(after_page(0, Some(250), 1001, 1000).is_err());
    assert!(after_page(0, None, 1001, 1000).is_err());
}

#[test]
fn the_last_page_must_complete_the_manifest_count() {
    assert_eq!(after_page(250, None, 1000, 1000).unwrap(), None);
    assert!(after_page(250, None, 999, 1000).is_err());
}
