use markhor_contract::git::DiffFileStatus;
use markhor_contract::git_status::{GitChangedFile, STATUS_FILE_CAP};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct StatusFacts {
    pub branch: Option<String>,
    pub detached: bool,
    pub no_commits: bool,
    pub upstream: Option<String>,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub changed: u32,
    pub files: Vec<GitChangedFile>,
}

/* input is `status --porcelain=v2 --branch -z` */
pub fn parse_status(text: &str) -> StatusFacts {
    let mut facts = StatusFacts::default();
    let mut tokens = text.split('\0').filter(|token| !token.is_empty());

    while let Some(token) = tokens.next() {
        if let Some(header) = token.strip_prefix("# ") {
            read_header(&mut facts, header);

            continue;
        }

        let old_path = (token.starts_with("2 "))
            .then(|| tokens.next().map(str::to_owned))
            .flatten();

        if let Some(file) = read_entry(token, old_path) {
            facts.changed = facts.changed.saturating_add(1);

            if facts.files.len() < STATUS_FILE_CAP {
                facts.files.push(file);
            }
        }
    }

    facts
}

fn read_header(facts: &mut StatusFacts, header: &str) {
    let (key, value) = header.split_once(' ').unwrap_or((header, ""));

    match key {
        "branch.oid" => facts.no_commits = value == "(initial)",
        "branch.head" if value == "(detached)" => facts.detached = true,
        "branch.head" => facts.branch = Some(value.to_owned()),
        "branch.upstream" => facts.upstream = Some(value.to_owned()),
        "branch.ab" => {
            let mut counts = value.split(' ');

            facts.ahead = counts
                .next()
                .and_then(|n| n.trim_start_matches('+').parse().ok());
            facts.behind = counts
                .next()
                .and_then(|n| n.trim_start_matches('-').parse().ok());
        }
        _ => {}
    }
}

fn read_entry(token: &str, old_path: Option<String>) -> Option<GitChangedFile> {
    let kind = token.chars().next()?;
    let (fields, status) = match kind {
        '1' => (9, token.get(2..4)?),
        '2' => (10, token.get(2..4)?),
        'u' => (11, token.get(2..4)?),
        '?' => {
            return Some(GitChangedFile {
                path: token.get(2..)?.to_owned(),
                old_path: None,
                status: DiffFileStatus::Added,
                submodule: false,
            });
        }
        _ => return None,
    };
    let path = token.splitn(fields, ' ').nth(fields - 1)?.to_owned();

    Some(GitChangedFile {
        path,
        old_path,
        status: status_of(kind, status),
        submodule: token.get(5..6) == Some("S"),
    })
}

fn status_of(kind: char, xy: &str) -> DiffFileStatus {
    if kind == '2' {
        return DiffFileStatus::Renamed;
    }

    if kind == 'u' {
        return DiffFileStatus::Modified;
    }

    if xy.contains('D') {
        return DiffFileStatus::Deleted;
    }

    if xy.starts_with('A') {
        return DiffFileStatus::Added;
    }

    DiffFileStatus::Modified
}

#[cfg(test)]
#[path = "git-status-parse-tests.rs"]
mod tests;
