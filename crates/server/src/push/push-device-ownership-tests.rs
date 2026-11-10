use super::*;
use crate::access::device_store::{mint_device, revoke_device};
use crate::push::input::PushTarget;
use crate::push::store::{list_subscriptions, save_subscription};

#[tokio::test]
async fn captured_delivery_snapshots_stop_authorizing_after_device_revocation() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join(DATABASE_FILE)).await.unwrap();
    let device = mint_device(dir.path(), "phone").unwrap();
    let id = device.device_id.clone();

    store
        .write(move |tx| {
            save_subscription(
                tx,
                &PushTarget {
                    endpoint: "https://push.test/device".to_owned(),
                    p256dh: "key".to_owned(),
                    auth: "auth".to_owned(),
                },
                Some(&id),
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let queued = store
        .read(|conn| list_subscriptions(conn))
        .await
        .unwrap()
        .remove(0);

    assert!(authorized(&store, dir.path(), &queued).await.unwrap());
    revoke_device(dir.path(), &device.device_id).unwrap();
    assert!(!authorized(&store, dir.path(), &queued).await.unwrap());
}

#[tokio::test]
async fn changing_endpoint_ownership_invalidates_old_delivery_snapshots() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join(DATABASE_FILE)).await.unwrap();

    store
        .write(|tx| {
            save_subscription(
                tx,
                &PushTarget {
                    endpoint: "https://push.test/device".to_owned(),
                    p256dh: "key".to_owned(),
                    auth: "auth".to_owned(),
                },
                None,
            )?;

            Ok(())
        })
        .await
        .unwrap();

    let queued = store
        .read(|conn| list_subscriptions(conn))
        .await
        .unwrap()
        .remove(0);

    store
        .write(|tx| {
            tx.execute(
                "UPDATE push_subscription_owners SET device_id = 'other-device'",
                [],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    assert!(!authorized(&store, dir.path(), &queued).await.unwrap());
}

#[test]
fn revoke_waits_while_a_restore_owns_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(DATABASE_FILE);

    drop(crate::store::open::open_writer(&path).unwrap());

    let restore = crate::access::private_file::lock_private(&path).unwrap();
    let data_dir = dir.path().to_path_buf();
    let (sent, done) = std::sync::mpsc::channel();

    std::thread::spawn(move || sent.send(revoke_subscriptions(&data_dir, "phone")));

    let waited = std::time::Duration::from_millis(300);

    assert!(done.recv_timeout(waited).is_err(), "revoke ran mid-restore");
    drop(restore);
    assert_eq!(
        done.recv_timeout(std::time::Duration::from_secs(10))
            .unwrap(),
        Ok(0)
    );
}
