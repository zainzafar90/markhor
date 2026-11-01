use crate::fleet::fleet_slot::{
    PRIMARY, SlotRecord, list_slots, read_record, slot_dir, write_record,
};

const SLOT: &str = "01920000-0000-7000-8000-000000000001";

fn text(path: &std::path::Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn primary_uses_the_core_folder_so_todays_pairing_carries_over() {
    assert_eq!(slot_dir("/core", PRIMARY), "/core");
}

#[test]
fn other_slots_live_under_servers_and_stray_folders_are_skipped() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    std::fs::create_dir_all(dir.path().join("servers").join("junk")).unwrap();
    std::fs::write(dir.path().join("servers").join("stray"), "x").unwrap();

    assert_eq!(
        list_slots(text(dir.path())),
        vec![PRIMARY.to_owned(), SLOT.to_owned()]
    );
    assert_eq!(slot_dir("/core", SLOT), format!("/core/servers/{SLOT}"));
}

#[test]
fn a_missing_servers_folder_still_lists_primary() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(list_slots(text(dir.path())), vec![PRIMARY.to_owned()]);
}

#[test]
fn a_damaged_record_opens_empty_and_is_not_fatal() {
    let dir = tempfile::tempdir().unwrap();

    std::fs::write(dir.path().join("server.json"), "{").unwrap();

    assert_eq!(read_record(text(dir.path())), SlotRecord::default());
}

#[test]
fn a_record_survives_a_write_and_read() {
    let dir = tempfile::tempdir().unwrap();
    let record = SlotRecord {
        environment_id: Some("env".into()),
        name: Some("VPS".into()),
        origin: Some("https://vps.test".into()),
    };

    write_record(text(dir.path()), &record).unwrap();

    assert_eq!(read_record(text(dir.path())), record);
}
