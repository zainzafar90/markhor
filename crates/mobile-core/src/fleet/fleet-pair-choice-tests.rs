use crate::fleet::fleet_pair::{Choice, choose_slot};
use crate::fleet::fleet_slot::{PRIMARY, SlotRecord};

fn saved(slot: &str, id: &str, origin: &str) -> (String, SlotRecord, bool) {
    let record = SlotRecord {
        environment_id: Some(id.into()),
        name: None,
        origin: Some(origin.into()),
    };

    (slot.into(), record, true)
}

fn empty(slot: &str) -> (String, SlotRecord, bool) {
    (slot.into(), SlotRecord::default(), false)
}

#[test]
fn the_same_id_at_a_new_address_replaces_that_server() {
    let slots = [saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-a", "https://new"),
        Choice::Existing {
            slot: "a".into(),
            same_server: true
        }
    );
}

#[test]
fn a_new_id_at_a_saved_address_replaces_that_row() {
    let slots = [saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-new", "https://a"),
        Choice::Existing {
            slot: "a".into(),
            same_server: false
        }
    );
}

#[test]
fn an_empty_slot_is_reused_before_a_new_one() {
    let slots = [empty(PRIMARY), saved("a", "env-a", "https://a")];

    assert_eq!(
        choose_slot(&slots, "env-new", "https://new"),
        Choice::Empty {
            slot: PRIMARY.into()
        }
    );
}

#[test]
fn a_new_server_with_every_slot_full_gets_a_new_slot() {
    let slots = [saved(PRIMARY, "env-a", "https://a")];

    assert_eq!(choose_slot(&slots, "env-b", "https://b"), Choice::New);
}

#[test]
fn an_empty_slots_old_record_never_matches() {
    let mut stale = saved("a", "env-a", "https://a");

    stale.2 = false;

    assert_eq!(
        choose_slot(&[stale], "env-a", "https://a"),
        Choice::Empty { slot: "a".into() }
    );
}
