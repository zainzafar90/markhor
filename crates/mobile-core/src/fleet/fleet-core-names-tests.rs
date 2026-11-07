use std::sync::Arc;

use crate::fleet::fleet_kit::{Vaults, open};
use crate::fleet::fleet_names::display_names;
use crate::fleet::fleet_slot::PRIMARY;

const SLOT: &str = "01920000-0000-7000-8000-000000000001";

fn row(slot: &str, name: Option<&str>, host: &str) -> (String, Option<String>, String) {
    (slot.into(), name.map(str::to_owned), host.into())
}

#[test]
fn matching_names_gain_their_host() {
    let names = display_names(&[
        row("a", Some("Mac"), "a.ts.net"),
        row("b", Some("Mac"), "b.ts.net"),
    ]);

    assert_eq!(names[0].1, "Mac (a.ts.net)");
    assert_eq!(names[1].1, "Mac (b.ts.net)");
}

#[test]
fn a_missing_machine_name_falls_back_to_the_host() {
    let names = display_names(&[row("a", None, "a.ts.net")]);

    assert_eq!(names[0].1, "a.ts.net");
}

#[tokio::test]
async fn two_servers_on_one_host_show_their_ports() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());

    std::fs::create_dir_all(dir.path().join("servers").join(SLOT)).unwrap();
    vaults.paired(PRIMARY, "https://box.test:7420");
    vaults.paired(SLOT, "https://box.test:7421");

    let fleet = open(dir.path(), &vaults);
    let names: Vec<String> = fleet.servers().into_iter().map(|each| each.name).collect();

    assert_eq!(names, vec!["box.test:7420", "box.test:7421"]);
}

#[test]
fn different_names_stay_short() {
    let names = display_names(&[
        row("a", Some("Mac"), "a.ts.net"),
        row("b", Some("VPS"), "b.ts.net"),
    ]);

    assert_eq!(names[1].1, "VPS");
}
