use std::sync::Arc;

use super::*;
use crate::session::session_check_kit::{
    MemVault, asking_chats, client, list_of, pairing, save_pairing, stub,
};
use crate::session::session_demo_kit::demo;

#[tokio::test]
async fn a_demo_check_names_which_chats_need_you_or_failed_and_nothing_else() {
    let session = demo().await;
    let alerts = session.check_attention().await.unwrap();
    let failed: Vec<_> = alerts.iter().filter(|each| each.failed).collect();
    let shown = format!("{alerts:?}");

    assert_eq!(alerts.len(), 4);
    assert_eq!(failed.len(), 1);
    assert!(!alerts[0].failed);
    assert!(!shown.contains("Migrate the billing job"), "no chat title");
}

struct Rig {
    session: Arc<crate::session::session_core::Session>,
    vault: Arc<MemVault>,
    dir: tempfile::TempDir,
    id: String,
    seen: Arc<std::sync::Mutex<Vec<crate::wire::wire_request::Request>>>,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(MemVault::default());
    let paired = pairing("https://a.test");
    let (script, seen) = stub(Some(list_of(asking_chats())));

    save_pairing(&vault, &paired);

    Rig {
        session: client(dir.path(), &vault, &paired, script),
        vault,
        dir,
        id: paired.pairing_id,
        seen,
    }
}

fn path(rig: &Rig) -> &str {
    rig.dir.path().to_str().unwrap()
}

#[tokio::test]
async fn the_first_check_only_seeds_the_baseline_and_a_check_is_one_request() {
    let rig = rig();

    assert!(rig.session.check_attention().await.unwrap().is_empty());
    assert_eq!(rig.seen.lock().unwrap().len(), 1);
    assert_eq!(rig.seen.lock().unwrap()[0].path, "/v1/conversations");
    assert_eq!(
        cache_alerts::load(path(&rig), &rig.id)
            .unwrap()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test]
async fn a_lost_told_file_never_announces_old_asks() {
    let rig = rig();

    rig.session.check_attention().await.unwrap();
    std::fs::remove_file(rig.dir.path().join(cache_alerts::FILE)).unwrap();

    assert!(rig.session.check_attention().await.unwrap().is_empty());
}

#[tokio::test]
async fn leaving_before_the_list_loaded_does_not_touch_the_baseline() {
    let rig = rig();

    rig.session.remember_attention();

    assert!(cache_alerts::load(path(&rig), &rig.id).unwrap().is_none());
}

#[tokio::test]
async fn an_alert_is_retold_until_the_platform_confirms_it() {
    let rig = rig();

    cache_alerts::save(path(&rig), &rig.id, &HashSet::new()).unwrap();

    let first = rig.session.check_attention().await.unwrap();
    let again = rig.session.check_attention().await.unwrap();

    assert_eq!((first.len(), again.len()), (2, 2), "nothing confirmed yet");

    let keys = vec![first[0].key.clone()];

    assert!(rig.session.confirm_told(&rig.id, &keys));

    let rest = rig.session.check_attention().await.unwrap();

    assert_eq!(rest.len(), 1);
    assert_ne!(rest[0].key, first[0].key);
}

#[tokio::test]
async fn confirming_for_a_pairing_that_is_gone_is_refused_and_writes_nothing() {
    let rig = rig();

    rig.session.check_attention().await.unwrap();
    save_pairing(&rig.vault, &pairing("https://b.test"));

    assert!(!rig.session.confirm_told(&rig.id, &["x".to_owned()]));
    assert!(
        !cache_alerts::load(path(&rig), &rig.id)
            .unwrap()
            .unwrap()
            .contains("x")
    );
}

#[tokio::test]
async fn a_check_while_unpaired_says_so() {
    use crate::ffi::ffi_listener::Notifier;
    use crate::session::session_core::{Options, Session};
    use crate::session::session_dispatch_kit::{NoVault, Quiet};

    let handle = tokio::runtime::Handle::current();
    let notifier = Notifier::new(Arc::new(Quiet), handle.clone()).unwrap();
    let options = Options {
        user_agent: "test".to_owned(),
        cache_dir: String::new(),
        allow_loopback_http: false,
    };
    let session = Session::new(handle, notifier, Arc::new(NoVault), options).unwrap();

    assert!(matches!(
        session.check_attention().await,
        Err(CoreError::Unpaired)
    ));
}
