use crate::tracker::counts::Counts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Searching,
    Live,
    Offline,
    TokenNeeded,
    NoServer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayState {
    pub link: Link,
    pub server: Option<String>,
    /* None: not known yet, never zero */
    pub counts: Option<Counts>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Plain,
    NeedsYou,
    Offline,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TrayView {
    pub icon: IconKind,
    pub title: Option<String>,
    pub status: String,
    pub runs: String,
    pub server: String,
}

fn plural(count: usize, one: &str, many: &str) -> String {
    match count {
        1 => format!("1 {one}"),
        _ => format!("{count} {many}"),
    }
}

pub fn waiting_count(state: &TrayState) -> usize {
    match (&state.link, &state.counts) {
        (Link::Live, Some(counts)) => counts.waiting.len(),
        _ => 0,
    }
}

pub fn view(state: &TrayState) -> TrayView {
    let waiting = waiting_count(state);
    let status = match state.link {
        Link::Live if waiting > 0 => format!("{} you", plural(waiting, "chat needs", "chats need")),
        Link::Live => "Connected".to_owned(),
        Link::Offline => "Offline, retrying".to_owned(),
        Link::TokenNeeded => "Open Markhor to pair this server".to_owned(),
        Link::Searching => "Looking for a server…".to_owned(),
        Link::NoServer => "No server answered".to_owned(),
    };
    let runs = match (&state.link, &state.counts) {
        (Link::Live, Some(counts)) if counts.running == 0 => "No active runs".to_owned(),
        (Link::Live, Some(counts)) => plural(counts.running, "active run", "active runs"),
        _ => "Active runs: unknown".to_owned(),
    };
    let icon = match state.link {
        Link::Offline | Link::NoServer => IconKind::Offline,
        _ if waiting > 0 => IconKind::NeedsYou,
        _ => IconKind::Plain,
    };

    TrayView {
        icon,
        title: (waiting > 0).then(|| waiting.to_string()),
        status,
        runs,
        server: format!("Server: {}", state.server.as_deref().unwrap_or("none")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::ids::ConversationId;

    use crate::tracker::counts::Waiting;

    fn live(running: usize, waiting: usize) -> TrayState {
        let item = Waiting {
            conversation_id: ConversationId::new_v7(),
            title: String::new(),
        };

        TrayState {
            link: Link::Live,
            server: Some("This Mac".to_owned()),
            counts: Some(Counts {
                running,
                waiting: vec![item; waiting],
            }),
        }
    }

    #[test]
    fn needs_you_changes_icon_and_title() {
        let view = view(&live(2, 1));

        assert_eq!(view.icon, IconKind::NeedsYou);
        assert_eq!(view.title.as_deref(), Some("1"));
        assert_eq!(view.status, "1 chat needs you");
        assert_eq!(view.runs, "2 active runs");
    }

    #[test]
    fn offline_never_claims_zero_runs() {
        let mut state = live(0, 3);
        state.link = Link::Offline;

        let view = view(&state);

        assert_eq!(view.icon, IconKind::Offline);
        assert_eq!(view.title, None);
        assert_eq!(view.runs, "Active runs: unknown");
    }

    #[test]
    fn quiet_connected_state() {
        let view = view(&live(0, 0));

        assert_eq!(
            (view.icon, view.status.as_str()),
            (IconKind::Plain, "Connected")
        );
        assert_eq!(view.runs, "No active runs");
    }
}
