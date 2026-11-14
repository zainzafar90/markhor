use super::stream_loop::StreamEnd;
use super::stream_loop_kit::{REASONING, RESYNC, Script, TEXT, TODOS, drive, event, record};
use super::stream_source::Resync;
use crate::ffi::ffi_records::ConnectionState;

#[tokio::test(start_paused = true)]
async fn reconnect_sends_last_event_id_and_heartbeats_are_ignored() {
    let resync = format!(
        "event: resync_required\ndata: {}\n\n",
        RESYNC.replace('\n', "")
    );
    let first = vec![
        ": heartbeat\n\n".to_owned(),
        format!("id: 5\nevent: run.text\ndata: {}\n\n", event(TEXT, 5)),
        "event: heartbeat\ndata: {}\n\n".to_owned(),
        record(6, REASONING),
    ];
    let (end, rig, seen) = drive(
        vec![Script::Body(first, false), Script::Body(vec![resync], true)],
        4,
    )
    .await;

    assert_eq!(end, StreamEnd::Resync);
    assert_eq!(*seen.seqs.lock().unwrap(), [5, 6]);
    assert_eq!(*seen.resyncs.lock().unwrap(), [Resync::ServerAsked]);
    assert_eq!(rig.requests[0], ("4".into(), None));
    assert_eq!(rig.requests[1], ("6".into(), Some("6".into())));
    assert_eq!(
        *seen.states.lock().unwrap(),
        [
            ConnectionState::Connected,
            ConnectionState::Reconnecting,
            ConnectionState::Connected
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_401_stops_at_once_and_reports_unauthorized() {
    let (end, rig, seen) = drive(vec![Script::Unauthorized], 0).await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(rig.requests.len(), 1);
    assert_eq!(*seen.unauthorized.lock().unwrap(), 1);
}

#[tokio::test(start_paused = true)]
async fn silence_past_45_seconds_drops_the_stream_and_reconnects() {
    let (end, rig, _) = drive(
        vec![
            Script::Body(vec![record(2, TEXT)], true),
            Script::Body(vec![record(3, REASONING)], false),
            Script::Unauthorized,
        ],
        1,
    )
    .await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(rig.requests[1], ("2".into(), Some("2".into())));
    assert_eq!(rig.requests[2], ("3".into(), Some("3".into())));
}

#[tokio::test(start_paused = true)]
async fn failed_attempts_back_off_then_read_offline() {
    let (_, _, seen) = drive(
        vec![
            Script::Down,
            Script::Down,
            Script::Down,
            Script::Down,
            Script::Unauthorized,
        ],
        0,
    )
    .await;

    assert_eq!(
        *seen.states.lock().unwrap(),
        [
            ConnectionState::Reconnecting,
            ConnectionState::Reconnecting,
            ConnectionState::Reconnecting,
            ConnectionState::Offline
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn an_event_from_another_journal_forces_a_resync() {
    let mut other: serde_json::Value = serde_json::from_str(TEXT).unwrap();

    other["journal_generation"] = 9.into();

    let chunk = format!("id: 7\ndata: {other}\n\n");
    let (end, _, seen) = drive(vec![Script::Body(vec![chunk], false)], 0).await;

    assert_eq!(end, StreamEnd::Resync);
    assert!(seen.seqs.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_unknown_event_type_is_skipped_and_its_cursor_advances() {
    let mut future: serde_json::Value = serde_json::from_str(TEXT).unwrap();

    future["type"] = "run.from_the_future".into();
    future["seq"] = 8.into();

    let chunks = vec![format!("id: 8\ndata: {future}\n\n"), record(9, TEXT)];
    let (_, rig, seen) = drive(vec![Script::Body(chunks, false), Script::Unauthorized], 0).await;

    assert_eq!(*seen.unknown.lock().unwrap(), 1);
    assert_eq!(*seen.seqs.lock().unwrap(), [9]);
    assert_eq!(rig.requests[1].1.as_deref(), Some("9"));
}

#[tokio::test(start_paused = true)]
async fn a_known_type_with_bad_data_forces_a_resync() {
    let mut broken: serde_json::Value = serde_json::from_str(TEXT).unwrap();

    broken["data"] = serde_json::json!({ "block_id": 1 });

    let (end, _, seen) = drive(
        vec![Script::Body(vec![format!("data: {broken}\n\n")], false)],
        0,
    )
    .await;

    assert_eq!(end, StreamEnd::Resync);
    assert_eq!(seen.resyncs.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn todo_events_decode_through_the_contract() {
    let (_, _, seen) = drive(
        vec![
            Script::Body(vec![record(11, TODOS)], false),
            Script::Unauthorized,
        ],
        0,
    )
    .await;

    assert_eq!(*seen.seqs.lock().unwrap(), [11]);
}

#[tokio::test(start_paused = true)]
async fn an_oversized_line_drops_the_connection_and_reconnects_from_the_cursor() {
    let huge = "x".repeat(1024 * 1024 + 1);
    let (end, rig, seen) = drive(
        vec![
            Script::Body(vec![record(2, TEXT), huge], true),
            Script::Unauthorized,
        ],
        1,
    )
    .await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(*seen.seqs.lock().unwrap(), [2]);
    assert_eq!(rig.requests[1], ("2".into(), Some("2".into())));
}

#[tokio::test(start_paused = true)]
async fn a_stalled_open_times_out_and_the_next_attempt_goes_ahead() {
    let (end, rig, _) = drive(vec![Script::Stall, Script::Unauthorized], 3).await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(rig.requests.len(), 2);
    assert_eq!(rig.requests[1], ("3".into(), None));
}

#[tokio::test(start_paused = true)]
async fn clone_frames_reach_the_listener_and_never_break_the_stream() {
    let id = "01920000-0000-7000-8000-0000000000a1";
    let frame = format!(
        "event: project.clone_progress\ndata: {{\"project_id\":\"{id}\",\"phase\":\"Receiving objects\",\"percent\":42}}\n\n"
    );
    let bad = "event: project.clone_progress\ndata: nope\n\n".to_owned();
    let (end, _, seen) = drive(
        vec![
            Script::Body(vec![frame, bad, record(7, REASONING)], false),
            Script::Unauthorized,
        ],
        4,
    )
    .await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(seen.clones.lock().unwrap().len(), 1);
    assert_eq!(seen.clones.lock().unwrap()[0].percent, Some(42));
    assert_eq!(*seen.seqs.lock().unwrap(), [7]);
    assert!(seen.resyncs.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn background_task_frames_reach_the_listener_and_never_break_the_stream() {
    let id = "01920000-0000-7000-8000-0000000000a2";
    let frame = format!(
        "event: conversation.background_tasks\ndata: {{\"conversation_id\":\"{id}\",\"awake\":false,\"tasks\":[{{\"id\":\"t1\",\"kind\":\"agent\",\"description\":\"scan\"}}],\"total\":1}}\n\n"
    );
    let bad = "event: conversation.background_tasks\ndata: nope\n\n".to_owned();
    let (end, _, seen) = drive(
        vec![
            Script::Body(vec![frame, bad, record(7, REASONING)], false),
            Script::Unauthorized,
        ],
        4,
    )
    .await;

    assert_eq!(end, StreamEnd::Unauthorized);
    assert_eq!(seen.tasks.lock().unwrap().len(), 1);
    assert_eq!(seen.tasks.lock().unwrap()[0].total, 1);
    assert_eq!(*seen.seqs.lock().unwrap(), [7]);
    assert!(seen.resyncs.lock().unwrap().is_empty());
}
