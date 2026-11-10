use super::*;

fn chat(title: &str) -> ChatLine {
    ChatLine {
        id: "c1".to_owned(),
        title: title.to_owned(),
        agent: "claude".to_owned(),
        state: "idle".to_owned(),
    }
}

#[test]
fn chats_line_up_under_their_headers() {
    let text = chats_text(&[chat("Fix login"), chat("A")]);
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(lines[0], "ID  TITLE      AGENT   STATE");
    assert_eq!(lines[1], "c1  Fix login  claude  idle");
    assert_eq!(lines[2], "c1  A          claude  idle");
}

#[test]
fn a_title_cannot_break_the_row() {
    let text = chats_text(&[chat("a\nb\u{1b}[31m")]);

    assert_eq!(text.lines().count(), 2);
    assert!(!text.contains('\u{1b}'));
}

#[test]
fn projects_list_id_name_and_path() {
    let project = ProjectLine {
        id: "p1".to_owned(),
        name: "Markhor".to_owned(),
        path: "/work/markhor".to_owned(),
    };

    assert_eq!(
        projects_text(&[project]),
        "ID  NAME     PATH\np1  Markhor  /work/markhor"
    );
}

#[test]
fn empty_lists_say_so() {
    assert_eq!(chats_text(&[]), "no chats");
    assert_eq!(projects_text(&[]), "no projects");
}
