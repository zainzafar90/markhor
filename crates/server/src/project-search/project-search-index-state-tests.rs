use super::*;

fn index(bytes: usize) -> Arc<Index> {
    let mut index = Index::new(Vec::new(), Duration::ZERO);

    index.bytes = bytes;

    Arc::new(index)
}

fn ready(state: &mut State, name: &str, bytes: usize, now: Instant) {
    state.live.insert(
        PathBuf::from(name),
        Live::new(Slot::Ready(index(bytes)), now),
    );
}

fn building(state: &mut State, name: &str, now: Instant) {
    let (_, receiver) = tokio::sync::watch::channel(false);

    state.live.insert(
        PathBuf::from(name),
        Live::new(Slot::Building(receiver), now),
    );
}

fn has(state: &State, name: &str) -> bool {
    state.live.contains_key(Path::new(name))
}

#[test]
fn a_fifth_index_evicts_the_least_recently_used_one() {
    let start = Instant::now();
    let mut state = State::default();

    for (at, name) in ["a", "b", "c", "d"].iter().enumerate() {
        ready(&mut state, name, 1, start + Duration::from_secs(at as u64));
    }

    assert!(state.make_room());
    assert!(!has(&state, "a"));
    assert_eq!(state.live.len(), MAX_LIVE - 1);
}

#[test]
fn a_touched_index_is_not_the_one_evicted() {
    let start = Instant::now();
    let mut state = State::default();

    for (at, name) in ["a", "b", "c", "d"].iter().enumerate() {
        ready(&mut state, name, 1, start + Duration::from_secs(at as u64));
    }

    state.touch(Path::new("a"), start + Duration::from_secs(10));
    state.make_room();

    assert!(has(&state, "a") && !has(&state, "b"));
}

#[test]
fn memory_is_capped_in_total_so_old_indexes_make_room_for_a_new_build() {
    let start = Instant::now();
    let mut state = State::default();

    ready(&mut state, "old", INDEX_BYTES, start);
    ready(
        &mut state,
        "new",
        INDEX_BYTES,
        start + Duration::from_secs(1),
    );

    assert!(state.make_room());
    assert!(!has(&state, "old") && has(&state, "new"));
    assert!(state.reserved() + INDEX_BYTES <= TOTAL_BYTES);
}

#[test]
fn a_build_in_flight_is_never_evicted_and_can_leave_no_room() {
    let start = Instant::now();
    let mut state = State::default();

    for name in ["a", "b", "c", "d"] {
        building(&mut state, name, start);
    }

    assert!(!state.make_room());
    assert_eq!(state.live.len(), 4);
}

#[test]
fn building_indexes_reserve_their_full_budget() {
    let mut state = State::default();

    building(&mut state, "a", Instant::now());
    building(&mut state, "b", Instant::now());

    assert_eq!(state.reserved(), 2 * INDEX_BYTES);
    assert!(!state.make_room());
}

#[test]
fn an_index_idle_past_the_limit_is_dropped_and_a_busy_one_stays() {
    let start = Instant::now();
    let mut state = State::default();

    ready(&mut state, "idle", 1, start);
    ready(&mut state, "busy", 1, start + IDLE_EVICT);
    building(&mut state, "slow", start);

    state.evict_idle(start + IDLE_EVICT + Duration::from_secs(1));

    assert!(!has(&state, "idle"));
    assert!(has(&state, "busy") && has(&state, "slow"));
}

#[test]
fn a_failed_folder_is_retried_only_after_the_cooldown() {
    let start = Instant::now();
    let mut state = State::default();

    state
        .live
        .insert(PathBuf::from("bad"), Live::new(Slot::Failed, start));

    state.evict_idle(start + FAILED_FOR - Duration::from_secs(1));

    assert!(has(&state, "bad"));

    state.evict_idle(start + FAILED_FOR + Duration::from_secs(1));

    assert!(!has(&state, "bad"));
}
