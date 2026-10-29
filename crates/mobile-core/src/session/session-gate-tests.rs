use super::*;

fn live_state() -> State {
    State::new(ConnectionState::Connected)
}

fn drop_and_return(state: &mut State) {
    for connection in [ConnectionState::Reconnecting, ConnectionState::Connected] {
        state.connection = connection;
        state.invalidate_link();
    }
}

#[test]
fn a_detail_read_on_the_live_link_can_be_allowed_once() {
    let mut state = live_state();
    let started = state.link;

    assert_eq!(state.confirm("a1", started, 24), (true, None));
    assert!(state.take_confirmation("a1"));
    assert!(!state.take_confirmation("a1"), "a send consumes it");
}

#[test]
fn a_detail_served_then_a_reconnect_refuses_allow() {
    let mut state = live_state();
    let started = state.link;

    state.confirm("a1", started, 24);
    drop_and_return(&mut state);

    assert!(!state.take_confirmation("a1"));
}

#[test]
fn a_confirmation_from_before_a_drop_does_not_revive_when_connected_again() {
    let mut state = live_state();
    let started = state.link;

    state.confirm("a1", started, 24);
    state.connection = ConnectionState::Reconnecting;
    state.invalidate_link();
    assert!(!state.take_confirmation("a1"));

    state.connection = ConnectionState::Connected;
    assert!(!state.take_confirmation("a1"));
}

#[test]
fn a_detail_response_landing_after_a_reconnect_is_not_confirmed() {
    let mut state = live_state();
    let started = state.link;

    drop_and_return(&mut state);

    assert_eq!(
        state.confirm("a1", started, 24),
        (false, Some(AllowBlock::NotLive))
    );
    assert!(!state.take_confirmation("a1"));
}

#[test]
fn a_resync_invalidates_every_confirmation() {
    let mut state = live_state();
    let started = state.link;

    state.confirm("a1", started, 24);
    state.invalidate_link();

    assert!(!state.take_confirmation("a1"));
}

#[test]
fn an_approval_at_the_cap_is_never_confirmed() {
    let mut state = live_state();
    let started = state.link;

    assert_eq!(
        state.confirm("big", started, 4096),
        (false, Some(AllowBlock::TooLong))
    );
    assert!(!state.take_confirmation("big"));
}

#[test]
fn the_generation_moves_only_when_the_bump_is_applied() {
    let mut state = live_state();
    let started = state.link;

    state.invalidate_link();
    assert_eq!(state.link, started, "marking does not move it");
    assert!(state.needs_bump);

    state.apply_bump();
    assert_eq!(state.link, started + 1);
    assert!(!state.needs_bump);

    let fresh = state.link;

    assert!(!state.confirm("a2", started, 24).0, "old read is stale");
    assert_eq!(state.confirm("a2", fresh, 24), (true, None));
}
