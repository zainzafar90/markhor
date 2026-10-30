use markhor_contract::event::Event;

/* marks and updates are not chat activity */
pub fn is_quiet(event: &Event) -> bool {
    matches!(
        event,
        Event::ConversationMarked(_)
            | Event::MessageBookmarked { .. }
            | Event::GitProgress(_)
            | Event::PrUpdated(_)
            | Event::FileSaved(_)
            | Event::McpToolCalled(_)
    )
}
