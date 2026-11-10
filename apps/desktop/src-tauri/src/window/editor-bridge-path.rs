use tauri::Url;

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

pub fn editor_file_path(url: &Url) -> Result<String, String> {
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

pub fn is_plain_absolute(path: &str) -> bool {
    path.starts_with('/')
        && !path.contains(['\0', '\\'])
        && path[1..]
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}
