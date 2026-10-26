use zenro_contract::event::Event;

/* marks, git progress and saves are not chat activity */
pub fn is_quiet(event: &Event) -> bool {
    matches!(
        event,
        Event::ConversationMarked(_)
            | Event::MessageBookmarked { .. }
            | Event::GitProgress(_)
            | Event::PrUpdated(_)
            | Event::FileSaved(_)
    )
}
