use std::time::{Duration, SystemTime};

use markhor_adapter_opencode::{OpenCodeAdapter, Timeouts};
use markhor_contract::adapter::Adapter;
use serde_json::json;

use crate::fake_opencode::{
    FakeOpenCode, collect, fake_with, fast_timeouts, process_gone, text_of,
};
use crate::server_life::write_wrapper;

const ACTIVE: &str = "/api/session/active";

/* its answer lands just after the log */
pub async fn checked_after_turn(fake: &FakeOpenCode, count: usize) {
    for _ in 0..100 {
        if fake.calls("GET", ACTIVE).len() >= count {
            break;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    tokio::time::sleep(Duration::from_millis(200)).await;
}

fn idle_soon() -> Timeouts {
    Timeouts {
        server_idle: Duration::from_millis(300),
        ..fast_timeouts()
    }
}

fn alive(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

async fn finished_turn(fake: &FakeOpenCode) -> OpenCodeAdapter {
    let (adapter, mut handle) = fake.start(idle_soon(), fake.request());

    collect(&mut handle).await;

    adapter
}

#[tokio::test]
async fn an_idle_server_with_native_work_is_kept_until_the_work_ends() {
    let fake = fake_with(
        "text-turn",
        json!({"busy": {"session": "ses_bg", "polls": 5}}),
    );
    let _adapter = finished_turn(&fake).await;

    tokio::time::sleep(Duration::from_millis(900)).await;

    assert!(alive(fake.logged_pid("pid")), "stopped with native work");
    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "kept after it ended"
    );
}

#[tokio::test]
async fn a_failed_activity_check_keeps_the_idle_server() {
    let fake = fake_with("text-turn", json!({"active": "fail"}));
    let _adapter = finished_turn(&fake).await;

    tokio::time::sleep(Duration::from_millis(1000)).await;

    assert!(
        alive(fake.logged_pid("pid")),
        "an unknown check is not idle"
    );
    assert!(fake.calls("GET", ACTIVE).len() >= 2, "rechecked");
}

#[tokio::test]
async fn a_server_without_an_activity_list_is_still_stopped_when_idle() {
    let fake = fake_with("text-turn", json!({"busy_status": 404}));
    let _adapter = finished_turn(&fake).await;

    assert!(
        process_gone(fake.logged_pid("pid")).await,
        "a 404 activity check kept the idle server"
    );
}

#[tokio::test]
async fn a_changed_binary_waits_while_the_old_server_has_native_work() {
    let fake = fake_with(
        "text-turn",
        json!({"busy": {"session": "ses_bg", "polls": 1000}}),
    );
    let dir = tempfile::TempDir::new().unwrap();
    let wrapper = dir.path().join("opencode");
    let old = SystemTime::now() - Duration::from_secs(3600);

    write_wrapper(&wrapper, &fake.binary, old);

    let adapter = OpenCodeAdapter::new(Some(wrapper.clone()), fast_timeouts());

    collect(&mut adapter.start_turn(fake.request()).unwrap()).await;
    checked_after_turn(&fake, 1).await;
    write_wrapper(&wrapper, &fake.binary, SystemTime::now());

    let events = collect(&mut adapter.start_turn(fake.request()).unwrap()).await;

    assert_eq!(text_of(&events), "Hello there!");
    assert_eq!(
        fake.calls("GET", "/api/info").len(),
        1,
        "the busy server stays"
    );
}
