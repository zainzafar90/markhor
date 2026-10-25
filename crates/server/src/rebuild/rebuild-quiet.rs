use zenro_contract::event::Event;

/* marks and git progress are not chat activity */
pub fn is_quiet(event: &Event) -> bool {
    matches!(
        event,
        Event::ConversationMarked(_) | Event::MessageBookmarked { .. } | Event::GitProgress(_)
    )
}
