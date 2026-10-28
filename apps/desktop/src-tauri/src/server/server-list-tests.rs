use super::*;
use crate::shell::settings::validate;

const MAC: &str = "http://100.88.140.26:7420";
const VPS: &str = "https://markhor.tailde7922.ts.net";

fn candidate(name: &str, origin: &str) -> Candidate {
    Candidate {
        name: name.to_owned(),
        origin: origin.to_owned(),
    }
}

fn settings_with_vps() -> DesktopSettings {
    let mut settings = DesktopSettings::default();

    settings.servers.push(SavedServer {
        name: "VPS".to_owned(),
        url: VPS.to_owned(),
    });
    settings
}

#[test]
fn a_link_for_a_saved_server_offers_a_switch_by_its_saved_name() {
    let known = [candidate("VPS", VPS)];

    assert_eq!(
        offer(&known, Some(MAC), VPS),
        Offer::Known {
            name: "VPS".to_owned()
        }
    );
}

#[test]
fn an_unknown_server_is_a_new_entry() {
    assert_eq!(offer(&[], Some(MAC), VPS), Offer::New);
}

#[test]
fn a_default_name_is_the_host_cut_to_a_valid_length() {
    let long = format!("https://{}.ts.net", "a".repeat(60));
    let name = default_name(&long);

    assert_eq!(name.chars().count(), 40);
    assert_eq!(clean_name(None, &long), Ok(name));
    assert_eq!(default_name(VPS), "markhor.tailde7922.ts.net");
}

#[test]
fn the_current_server_is_never_offered_a_switch() {
    let known = [candidate("VPS", VPS)];

    assert_eq!(offer(&known, Some(VPS), VPS), Offer::Current);
}

#[test]
fn menu_labels_show_name_and_full_origin_and_check_only_the_current_server() {
    let known = [candidate("Mac", MAC), candidate("VPS", VPS)];
    let entries = menu_entries(&known, Some(&known[1]));

    assert_eq!(entries[0].label, "Mac (http://100.88.140.26:7420)");
    assert_eq!(entries[1].label, "VPS (https://markhor.tailde7922.ts.net)");
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.checked)
            .collect::<Vec<_>>(),
        [false, true]
    );
}

#[test]
fn a_current_server_missing_from_the_list_is_still_shown_and_checked() {
    let current = candidate("Last used", "http://127.0.0.1:7499");
    let entries = menu_entries(&[candidate("Mac", MAC)], Some(&current));

    assert_eq!(entries.len(), 2);
    assert!(entries[1].checked);
}

#[test]
fn nothing_is_checked_before_a_server_is_chosen() {
    let entries = menu_entries(&[candidate("Mac", MAC)], None);

    assert!(!entries[0].checked);
}

#[test]
fn the_launchd_server_joins_the_saved_ones() {
    let known = known_servers(&settings_with_vps(), Some(MAC.to_owned()));
    let origins: Vec<_> = known.iter().map(|item| item.origin.as_str()).collect();

    assert_eq!(origins, [MAC, "http://127.0.0.1:7420", VPS]);
}

#[test]
fn a_new_server_is_saved_by_origin_with_the_given_name() {
    let mut settings = DesktopSettings::default();

    assert_eq!(
        add_server(
            &mut settings,
            &format!("{VPS}/x#token=secret"),
            Some(" VPS ")
        ),
        Ok("VPS".to_owned())
    );
    assert_eq!(settings.servers[1].url, VPS);
    assert_eq!(validate(&settings), Ok(()));
}

#[test]
fn a_blank_name_falls_back_to_the_host() {
    assert_eq!(
        clean_name(Some("   "), VPS),
        Ok("markhor.tailde7922.ts.net".to_owned())
    );
    assert_eq!(
        clean_name(None, VPS),
        Ok("markhor.tailde7922.ts.net".to_owned())
    );
}

#[test]
fn a_name_with_control_characters_is_refused() {
    assert!(clean_name(Some("a\nb"), VPS).is_err());
}

#[test]
fn a_name_over_forty_characters_is_refused() {
    assert!(clean_name(Some(&"x".repeat(41)), VPS).is_err());
    assert!(clean_name(Some(&"x".repeat(40)), VPS).is_ok());
}

#[test]
fn adding_a_saved_origin_keeps_the_list_and_the_saved_name() {
    let mut settings = settings_with_vps();

    assert_eq!(
        add_server(&mut settings, VPS, Some("Other")),
        Ok("VPS".to_owned())
    );
    assert_eq!(settings.servers.len(), 2);
}

#[test]
fn adding_a_non_http_address_is_refused_and_changes_nothing() {
    let mut settings = DesktopSettings::default();

    assert!(add_server(&mut settings, "ftp://host", None).is_err());
    assert_eq!(settings.servers.len(), 1);
}
