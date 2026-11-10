use serde::Serialize;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ChatLine {
    pub id: String,
    pub title: String,
    pub agent: String,
    pub state: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct ProjectLine {
    pub id: String,
    pub name: String,
    pub path: String,
}

/* control chars would break rows */
pub(super) fn cell(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

pub(super) fn table(headers: &[&str], rows: Vec<Vec<String>>) -> String {
    let rows: Vec<Vec<String>> = rows
        .into_iter()
        .map(|row| row.iter().map(|text| cell(text)).collect())
        .collect();
    let widths: Vec<usize> = (0..headers.len())
        .map(|at| {
            rows.iter()
                .map(|row| row[at].chars().count())
                .chain([headers[at].len()])
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |cells: Vec<&str>| {
        cells
            .iter()
            .zip(&widths)
            .map(|(text, width)| format!("{text:<width$}"))
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_owned()
    };
    let mut lines = vec![line(headers.to_vec())];

    lines.extend(
        rows.iter()
            .map(|row| line(row.iter().map(String::as_str).collect())),
    );

    lines.join("\n")
}

pub fn chats_text(chats: &[ChatLine]) -> String {
    if chats.is_empty() {
        return "no chats".to_owned();
    }

    let rows = chats
        .iter()
        .map(|c| {
            vec![
                c.id.clone(),
                c.title.clone(),
                c.agent.clone(),
                c.state.clone(),
            ]
        })
        .collect();

    table(&["ID", "TITLE", "AGENT", "STATE"], rows)
}

pub fn projects_text(projects: &[ProjectLine]) -> String {
    if projects.is_empty() {
        return "no projects".to_owned();
    }

    let rows = projects
        .iter()
        .map(|p| vec![p.id.clone(), p.name.clone(), p.path.clone()])
        .collect();

    table(&["ID", "NAME", "PATH"], rows)
}

#[cfg(test)]
#[path = "maintenance-list-tests.rs"]
mod tests;
