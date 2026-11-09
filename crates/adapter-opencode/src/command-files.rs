use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind, compact_command};
use serde_json::Value;

const MAX_COMMANDS: usize = 200;
const MAX_FILES: usize = 400;
const MAX_DEPTH: usize = 4;
const MAX_ANCESTORS: usize = 24;
pub(crate) const MAX_FILE_BYTES: u64 = 64 * 1024;

type Found = BTreeMap<String, Option<String>>;

/* OpenCode's global config folder; never created */
pub fn global_config_dir() -> Option<PathBuf> {
    let from = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());

    from("OPENCODE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| from("XDG_CONFIG_HOME").map(|xdg| PathBuf::from(xdg).join("opencode")))
        .or_else(|| from("HOME").map(|home| PathBuf::from(home).join(".config/opencode")))
}

/* compact first; nearer folders win, files beat json */
pub fn read_commands(global: Option<&Path>, cwd: &Path) -> Vec<AgentCommand> {
    let mut found = Found::new();
    let mut files = 0;

    if let Some(global) = global {
        read_folder(global, &mut files, &mut found);
    }

    let mut ancestors: Vec<&Path> = cwd.ancestors().take(MAX_ANCESTORS).collect();

    ancestors.reverse();

    for ancestor in ancestors {
        read_json(&ancestor.join("opencode.json"), &mut found);
        read_json(&ancestor.join("opencode.jsonc"), &mut found);
        read_folder(&ancestor.join(".opencode"), &mut files, &mut found);
    }

    let mut commands = vec![compact_command()];

    for (name, description) in found {
        if commands.len() >= MAX_COMMANDS {
            break;
        }

        if commands.iter().all(|known| known.name != name) {
            commands.push(AgentCommand {
                name,
                description,
                kind: AgentCommandKind::Command,
            });
        }
    }

    commands
}

fn read_folder(folder: &Path, files: &mut usize, found: &mut Found) {
    read_json(&folder.join("opencode.json"), found);
    read_json(&folder.join("opencode.jsonc"), found);

    for kind in ["command", "commands"] {
        let root = folder.join(kind);

        scan(&root, &root, 0, files, found);
    }
}

/* a fifo would block a plain open */
fn open_nonblocking(path: &Path) -> Option<fs::File> {
    let mut options = fs::OpenOptions::new();

    options.read(true);

    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);

    options.open(path).ok()
}

fn read_capped(path: &Path) -> Option<String> {
    let mut text = String::new();
    let file = open_nonblocking(path)?;
    let meta = file.metadata().ok()?;

    if !meta.is_file() {
        return None;
    }

    if meta.len() > MAX_FILE_BYTES {
        tracing::debug!(path = %path.display(), "opencode file over the byte cap");

        return None;
    }

    file.take(MAX_FILE_BYTES).read_to_string(&mut text).ok()?;

    Some(text)
}

/* jsonc with comments is skipped */
fn read_json(path: &Path, found: &mut Found) {
    let Some(text) = read_capped(path) else {
        return;
    };
    let Ok(config) = serde_json::from_str::<Value>(&text) else {
        return;
    };

    for key in ["command", "commands"] {
        let Some(entries) = config.get(key).and_then(Value::as_object) else {
            continue;
        };

        for (name, entry) in entries {
            let description = entry.get("description").and_then(Value::as_str);

            insert(found, name, description.map(str::to_owned));
        }
    }
}

fn scan(root: &Path, folder: &Path, depth: usize, files: &mut usize, found: &mut Found) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();

    paths.sort();

    for path in paths {
        if path.is_dir() {
            if depth < MAX_DEPTH {
                scan(root, &path, depth + 1, files, found);
            }

            continue;
        }

        if path.extension().is_none_or(|ext| ext != "md") || *files >= MAX_FILES {
            continue;
        }

        *files += 1;

        let Some(name) = path.strip_prefix(root).ok().and_then(command_name) else {
            continue;
        };

        insert(
            found,
            &name,
            read_capped(&path).and_then(|text| front_description(&text)),
        );
    }
}

fn insert(found: &mut Found, name: &str, description: Option<String>) {
    if !name.is_empty() && !name.contains(char::is_whitespace) {
        found.insert(name.to_owned(), description);
    }
}

/* relative path without .md, joined by slashes */
fn command_name(relative: &Path) -> Option<String> {
    let mut parts = Vec::new();
    let bare = relative.with_extension("");

    for part in bare.components() {
        parts.push(part.as_os_str().to_str()?);
    }

    Some(parts.join("/"))
}

/* the frontmatter's description line only */
fn front_description(text: &str) -> Option<String> {
    let body = text.strip_prefix("---")?;
    let (front, _) = body.split_once("\n---")?;
    let line = front
        .lines()
        .find_map(|line| line.strip_prefix("description:"))?;
    let value = line.trim().trim_matches(['"', '\'']).trim();

    (!value.is_empty()).then(|| value.to_owned())
}

#[cfg(test)]
#[path = "command-files-tests.rs"]
mod tests;
