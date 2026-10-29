use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, unread, waiting};
use crate::session::session_demo_kit::demo;

#[test]
fn thirty_minutes_away_opens_a_window_and_less_does_not() {
    let chats = [waiting(4), unread(9)];
    let mut state = AwayState::default();

    state.leave(NOW - 29 * MINUTE, &[]);
    assert!(!state.come_back(NOW, None));
    assert!(state.summary(&chats).is_none());

    state.leave(NOW - 134 * MINUTE, &[]);
    assert!(state.come_back(NOW, None));

    let summary = state.summary(&chats).unwrap();

    assert_eq!(summary.label, "2h 14m");
    assert_eq!(summary.stops.len(), 2);
}

#[test]
fn the_first_leave_wins_and_a_killed_app_can_restore_it() {
    let mut state = AwayState::default();

    assert_eq!(state.leave(NOW - 60 * MINUTE, &[]), NOW - 60 * MINUTE);
    assert_eq!(state.leave(NOW - 10 * MINUTE, &[]), NOW - 60 * MINUTE);
    assert!(state.come_back(NOW, None));

    let mut cold = AwayState::default();

    assert!(cold.come_back(NOW, Some((NOW - 90 * MINUTE, Vec::new()))));
    assert!(!AwayState::default().come_back(NOW, None));
}

#[tokio::test]
async fn demo_away_shows_a_row_and_done_clears_it() {
    let session = demo().await;

    assert!(session.lock().snapshot(NOW).away.is_none());
    session.fake_away(134);

    let away = session
        .lock()
        .snapshot(crate::session::session_clock::now_ms())
        .away;

    assert_eq!(
        away.as_ref().map(|each| each.label.as_str()),
        Some("2h 14m")
    );
    assert!(away.is_some_and(|each| !each.stops.is_empty()));
    session.dismiss_away();
    assert!(session.lock().snapshot(NOW).away.is_none());
}
