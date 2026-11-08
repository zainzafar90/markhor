use super::*;

fn chat() -> ConversationId {
    ConversationId::new_v7()
}

fn turns(ordinals: &[u64]) -> Vec<Turn> {
    ordinals.iter().map(|&ordinal| (ordinal, false)).collect()
}

fn held(cache: &TurnCache, chat: ConversationId) -> Option<Vec<Turn>> {
    cache.read(chat, <[Turn]>::to_vec)
}

fn filled(cache: &TurnCache, ordinals: &[u64]) -> ConversationId {
    let id = chat();

    assert!(cache.fill(id, turns(ordinals), cache.epoch(id)));

    id
}

const TURN_BYTES: usize = std::mem::size_of::<Turn>();

fn ordinals(count: u64) -> Vec<u64> {
    (1..=count).collect()
}

fn capped_at_three_lists() -> TurnCache {
    TurnCache::with_cap_bytes(3 * (100 * TURN_BYTES + ENTRY_BYTES) + 1)
}

#[test]
fn the_oldest_opened_chat_goes_first_at_the_byte_cap() {
    let cache = capped_at_three_lists();
    let first = filled(&cache, &ordinals(100));
    let second = filled(&cache, &ordinals(100));
    let third = filled(&cache, &ordinals(100));

    assert!(held(&cache, first).is_some(), "opening it again renews it");

    let newest = filled(&cache, &ordinals(100));

    assert!(cache.holds(first) && cache.holds(third) && cache.holds(newest));
    assert!(!cache.holds(second), "the least recently opened goes");
}

#[test]
fn many_small_lists_fit_where_one_huge_list_does_not() {
    let cache = capped_at_three_lists();
    let small: Vec<ConversationId> = (0..40).map(|_| filled(&cache, &[1])).collect();
    let huge = filled(&cache, &ordinals(1000));

    assert!(!cache.holds(huge), "a list over the whole cap is not kept");
    assert!(small.iter().all(|chat| cache.holds(*chat)));
}

#[test]
fn an_append_that_outgrows_the_cap_drops_the_oldest_chat() {
    let cache = capped_at_three_lists();
    let oldest = filled(&cache, &ordinals(100));
    let growing = filled(&cache, &ordinals(100));
    let other = filled(&cache, &ordinals(50));

    cache.apply(&[TurnChange::Appended(growing, 101)]);

    assert!(!cache.holds(oldest), "growth pushes the oldest out");
    assert!(cache.holds(growing) && cache.holds(other));
}

#[test]
fn a_fill_from_before_a_change_is_refused() {
    let cache = TurnCache::default();
    let id = chat();
    let started = cache.epoch(id);

    cache.apply(&[TurnChange::Dropped(id)]);

    assert!(!cache.fill(id, turns(&[1, 3]), started));
    assert!(!cache.holds(id));
}

#[test]
fn a_change_to_another_chat_does_not_refuse_a_fill() {
    let cache = TurnCache::default();
    let id = chat();
    let started = cache.epoch(id);
    let other = (0..)
        .map(|_| chat())
        .find(|other| stripe(*other) != stripe(id))
        .unwrap();

    cache.apply(&[TurnChange::Appended(other, 1)]);

    assert!(cache.fill(id, turns(&[1, 3]), started));
    assert!(cache.holds(id));
}

#[test]
fn a_new_turn_is_added_once_in_place() {
    let cache = TurnCache::default();
    let id = filled(&cache, &[1, 3]);

    cache.apply(&[TurnChange::Appended(id, 5), TurnChange::Appended(id, 5)]);

    assert_eq!(held(&cache, id), Some(turns(&[1, 3, 5])));
}

#[test]
fn a_new_turn_below_the_last_cannot_be_patched_so_the_chat_goes() {
    let cache = TurnCache::default();
    let id = filled(&cache, &[1, 7]);

    cache.apply(&[TurnChange::Appended(id, 4)]);

    assert!(!cache.holds(id));
}

#[test]
fn a_bookmark_flips_one_turn_in_place() {
    let cache = TurnCache::default();
    let id = filled(&cache, &[1, 3, 5]);

    cache.apply(&[TurnChange::Bookmarked(id, 3, true)]);
    assert_eq!(
        held(&cache, id),
        Some(vec![(1, false), (3, true), (5, false)])
    );

    cache.apply(&[TurnChange::Bookmarked(id, 3, false)]);
    assert_eq!(held(&cache, id), Some(turns(&[1, 3, 5])));
}

#[test]
fn a_bookmark_on_a_turn_the_list_lacks_drops_the_chat() {
    let cache = TurnCache::default();
    let id = filled(&cache, &[1, 5]);

    cache.apply(&[TurnChange::Bookmarked(id, 3, true)]);

    assert!(!cache.holds(id));
}

#[test]
fn a_drop_leaves_other_chats_alone() {
    let cache = TurnCache::default();
    let gone = filled(&cache, &[1]);
    let stays = filled(&cache, &[1, 2]);

    cache.apply(&[TurnChange::Dropped(gone)]);

    assert!(!cache.holds(gone));
    assert_eq!(held(&cache, stays), Some(turns(&[1, 2])));
}

#[test]
fn changes_to_a_chat_that_is_not_held_add_nothing() {
    let cache = TurnCache::default();
    let id = chat();

    cache.apply(&[
        TurnChange::Appended(id, 1),
        TurnChange::Bookmarked(id, 1, true),
    ]);

    assert!(!cache.holds(id));
}

#[test]
fn a_lone_list_that_grows_past_the_cap_on_append_is_evicted() {
    let cache = TurnCache::with_cap_bytes(100 * TURN_BYTES + ENTRY_BYTES + 1);
    let only = filled(&cache, &ordinals(100));
    let appends: Vec<TurnChange> = (101..=300).map(|n| TurnChange::Appended(only, n)).collect();

    cache.apply(&appends);

    assert!(!cache.holds(only));
}
