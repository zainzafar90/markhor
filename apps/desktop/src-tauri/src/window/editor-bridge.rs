use std::process::Command;

use tauri::{State, Url, Webview};

use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;

/* scheme and host must both match */
const EDITOR_HOSTS: [(&str, [&str; 2]); 3] = [
    ("vscode", ["file", "vscode-remote"]),
    ("cursor", ["file", "vscode-remote"]),
    ("zed", ["file", "ssh"]),
];
const REMOTE_PREFIX: &str = "/ssh-remote+";

fn is_ssh_host(host: &str) -> bool {
    host.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._@-".contains(c))
}

/* strips an editor's trailing :line:column */
fn without_position(path: &str) -> &str {
    let mut path = path;

    for _ in 0..2 {
        match path.rsplit_once(':') {
            Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => {
                path = head;
            }
            _ => break,
        }
    }

    path
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = text.get(at + 1..at + 3)?;

            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }

    String::from_utf8(out).ok()
}

/* splits "host/abs/path" and checks the host */
fn after_ssh_host(rest: &str) -> Result<&str, String> {
    let (name, _) = rest.split_once('/').ok_or("the url has no file")?;

    if !is_ssh_host(name) {
        return Err("the ssh host is not valid".to_owned());
    }

    Ok(&rest[name.len()..])
}

fn editor_file_path(url: &Url) -> Result<String, String> {
    let path = url.path();
    let file = match url.host_str() {
        Some("file") => path,
        Some("vscode-remote") => after_ssh_host(
            path.strip_prefix(REMOTE_PREFIX)
                .ok_or("only ssh remotes open")?,
        )?,
        Some("ssh") => after_ssh_host(path.strip_prefix('/').ok_or("the url has no file")?)?,
        _ => return Err("that is not an editor address".to_owned()),
    };

    percent_decode(without_position(file)).ok_or_else(|| "the path is not valid".to_owned())
}

fn is_plain_absolute(path: &str) -> bool {
    path.starts_with('/')
        && !path.contains(['\0', '\\'])
        && path[1..]
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

/* the editor must open a file under the project root */
pub fn check_editor_url(text: &str, root: &str) -> Result<Url, String> {
    let url = Url::parse(text).map_err(|_| "that is not an editor address")?;
    let host = url.host_str();
    let known = EDITOR_HOSTS
        .iter()
        .any(|(scheme, hosts)| *scheme == url.scheme() && host.is_some_and(|h| hosts.contains(&h)));

    if !known || url.query().is_some() || url.fragment().is_some() {
        return Err("only an editor file address opens".to_owned());
    }

    let file = editor_file_path(&url)?;

    if !is_plain_absolute(root) || !is_plain_absolute(&file) {
        return Err("the path is not a plain absolute path".to_owned());
    }

    if !file.starts_with(&format!("{root}/")) {
        return Err("the file is outside the project".to_owned());
    }

    Ok(url)
}

#[tauri::command]
pub fn editor_open(
    webview: Webview,
    shell: State<'_, Shell>,
    url: String,
    root: String,
) -> Result<(), String> {
    if !from_server_page(&webview, &shell) {
        return Err("editors open only from Markhor's own page".to_owned());
    }

    let target = check_editor_url(&url, &root)?;

    Command::new("/usr/bin/open")
        .arg(target.as_str())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("cannot open the editor: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/Users/me/app";

    #[test]
    fn editor_urls_markhor_builds_open() {
        for text in [
            "vscode://file/Users/me/app/src/a.ts:12:5",
            "cursor://file/Users/me/app/src/a.ts:12",
            "zed://file/Users/me/app/src/a.ts:12:5",
            "vscode://file/Users/me/app/my%20dir/a.ts",
            "vscode://vscode-remote/ssh-remote+vps/Users/me/app/a.ts:3:1",
            "cursor://vscode-remote/ssh-remote+vps/Users/me/app/a.ts:3:1",
            "zed://ssh/vps/Users/me/app/a.ts",
        ] {
            assert!(check_editor_url(text, ROOT).is_ok(), "{text}");
        }
    }

    #[test]
    fn other_hosts_schemes_and_queries_are_refused() {
        for text in [
            "vscode://vscode.git/clone?url=https://evil.example/x.git",
            "vscode://ms-vscode.remote/open",
            "cursor://anysphere.cursor-deeplink/prompt?text=run",
            "zed://extension/evil",
            "zed://vscode-remote/x",
            "vscode://ssh/x",
            "vscode://file/Users/me/app/a.ts?windowId=_blank",
            "zed://file/Users/me/app/a.ts#frag",
            "vscode://vscode-remote/wsl+Ubuntu/Users/me/app/a.ts",
            "vscode://vscode-remote/dev-container+abc/Users/me/app/a.ts",
            "vscode://vscode-remote/ssh-remote+-oProxy/Users/me/app/a.ts",
            "jetbrains://gateway/x",
            "file:///etc/passwd",
            "https://example.com/Users/me/app/a.ts",
        ] {
            assert!(check_editor_url(text, ROOT).is_err(), "{text}");
        }
    }

    #[test]
    fn a_file_outside_or_escaping_the_project_is_refused() {
        for text in [
            "vscode://file/Users/me/other/a.ts",
            "vscode://file/Users/me/app",
            "vscode://file/Users/me/app/../secret",
            "vscode://file/Users/me/app/%2e%2e/secret",
            "vscode://file/Users/me/app2/a.ts",
            "vscode://file/Users/me/app//a.ts",
            "vscode://file/Users/me/app/a%00.ts",
            "vscode://file/Users/me/app/a%5Cb.ts",
            "zed://ssh/vps/Users/me/other/a.ts",
        ] {
            assert!(check_editor_url(text, ROOT).is_err(), "{text}");
        }
    }

    #[test]
    fn a_relative_or_odd_project_root_is_refused() {
        for root in ["app", "/", "/Users/me/../app", "/Users/me/app/", ""] {
            assert!(
                check_editor_url("vscode://file/Users/me/app/a.ts", root).is_err(),
                "{root}"
            );
        }
    }

    #[test]
    fn the_command_is_wired_into_the_bridge_build_handler_and_capability() {
        let bridge = include_str!("page-bridge.js");
        let build = include_str!("../../build.rs");
        let app = include_str!("../desktop-app.rs");
        let connect = include_str!("../shell/server-attach.rs");

        assert!(bridge.contains("\"editor_open\""));
        assert!(build.contains("\"editor_open\""));
        assert!(app.contains("editor_open"));
        assert!(connect.contains("\"allow-editor-open\""));
    }
}
