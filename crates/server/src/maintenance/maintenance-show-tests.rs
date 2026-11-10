use super::*;

fn detail(text: &str) -> ChatDetail {
    ChatDetail {
        id: "c1".to_owned(),
        title: "Fix\u{1b}[31m".to_owned(),
        agent: "claude".to_owned(),
        state: "idle".to_owned(),
        messages: vec![Message {
            role: "user".to_owned(),
            text: text.to_owned(),
        }],
    }
}

#[test]
fn chat_keeps_line_breaks_and_drops_escapes() {
    let text = chat_text(&detail("a\nb\u{1b}[0m\u{7}"));

    assert_eq!(text, "Fix [31m\nc1  idle  claude\n\n[user]\na\nb[0m");
}

#[test]
fn worktrees_list_and_empty() {
    assert_eq!(worktrees_text(&[]), "no worktrees");

    let line = WorktreeLine {
        id: "w1".to_owned(),
        branch: "feat".to_owned(),
        state: "active".to_owned(),
        path: "/p".to_owned(),
        chat: "c1".to_owned(),
    };

    assert_eq!(
        worktrees_text(&[line]),
        "ID  BRANCH  STATE   PATH  CHAT\nw1  feat    active  /p    c1"
    );
}
