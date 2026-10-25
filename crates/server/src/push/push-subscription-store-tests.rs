use super::*;
use crate::store::schema_push::PUSH_DDL;

fn database() -> Connection {
    let conn = Connection::open_in_memory().unwrap();

    conn.execute_batch(PUSH_DDL).unwrap();
    conn
}

fn target(endpoint: &str, auth: &str) -> PushTarget {
    PushTarget {
        endpoint: endpoint.to_owned(),
        p256dh: "key".to_owned(),
        auth: auth.to_owned(),
    }
}

#[test]
fn resubscribing_the_same_endpoint_keeps_one_row_and_its_id_with_new_keys() {
    let conn = database();
    let first = save_subscription(&conn, &target("https://push.test/a", "one")).unwrap();
    let again = save_subscription(&conn, &target("https://push.test/a", "two")).unwrap();
    let rows = list_subscriptions(&conn).unwrap();

    assert_eq!(first, again);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].target.auth, "two");
}

#[test]
fn a_gone_endpoint_is_pruned_unless_it_resubscribed_with_new_keys_meanwhile() {
    let conn = database();
    let id = save_subscription(&conn, &target("https://push.test/a", "one")).unwrap();
    let stale = StoredSubscription {
        subscription_id: id,
        target: target("https://push.test/a", "one"),
    };

    save_subscription(&conn, &target("https://push.test/a", "two")).unwrap();
    assert!(!prune_gone(&conn, &stale).unwrap());
    assert_eq!(list_subscriptions(&conn).unwrap().len(), 1);

    let current = list_subscriptions(&conn).unwrap().remove(0);

    assert!(prune_gone(&conn, &current).unwrap());
    assert!(list_subscriptions(&conn).unwrap().is_empty());
}

#[test]
fn the_device_cap_rejects_new_endpoints_but_not_known_ones() {
    let conn = database();

    for n in 0..MAX_SUBSCRIPTIONS {
        save_subscription(&conn, &target(&format!("https://push.test/{n}"), "a")).unwrap();
    }

    assert!(save_subscription(&conn, &target("https://push.test/new", "a")).is_err());
    assert!(save_subscription(&conn, &target("https://push.test/0", "b")).is_ok());
}

#[test]
fn removing_and_clearing_delete_rows() {
    let conn = database();
    let id = save_subscription(&conn, &target("https://push.test/a", "a")).unwrap();

    save_subscription(&conn, &target("https://push.test/b", "a")).unwrap();

    assert!(remove_subscription(&conn, id).unwrap());
    assert!(!remove_subscription(&conn, id).unwrap());
    assert_eq!(clear_subscriptions(&conn).unwrap(), 1);
    assert!(list_subscriptions(&conn).unwrap().is_empty());
}
