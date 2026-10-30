use tauri::Url;

/* editor URLs Markhor builds: scheme and host must both match */
const EDITOR_HOSTS: [(&str, [&str; 2]); 3] = [
    ("vscode", ["file", "vscode-remote"]),
    ("cursor", ["file", "vscode-remote"]),
    ("zed", ["file", "ssh"]),
];

pub fn may_open_outside(url: &Url) -> bool {
    if matches!(url.scheme(), "http" | "https" | "mailto") {
        return true;
    }

    let host = url.host_str();

    EDITOR_HOSTS
        .iter()
        .any(|(scheme, hosts)| *scheme == url.scheme() && host.is_some_and(|h| hosts.contains(&h)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(text: &str) -> bool {
        Url::parse(text).is_ok_and(|url| may_open_outside(&url))
    }

    #[test]
    fn web_and_mail_links_still_open() {
        for text in [
            "https://example.com/a",
            "http://example.com",
            "mailto:a@b.co",
        ] {
            assert!(allowed(text), "{text}");
        }
    }

    #[test]
    fn editor_urls_markhor_builds_open() {
        for text in [
            "vscode://file/Users/me/app/src/a.ts:12:5",
            "cursor://file/Users/me/app/src/a.ts:12",
            "zed://file/Users/me/app/src/a.ts:12:5",
            "vscode://vscode-remote/ssh-remote+vps/home/me/app/a.ts:3:1",
            "cursor://vscode-remote/ssh-remote+vps/home/me/app/a.ts:3:1",
            "zed://ssh/vps/home/me/app/a.ts",
        ] {
            assert!(allowed(text), "{text}");
        }
    }

    #[test]
    fn other_hosts_and_schemes_stay_refused() {
        for text in [
            "vscode://vscode.git/clone?url=https://evil.example/x.git",
            "vscode://ms-vscode.remote/open",
            "cursor://anysphere.cursor-deeplink/prompt?text=run",
            "zed://extension/evil",
            "zed://vscode-remote/x",
            "vscode://ssh/x",
            "jetbrains://gateway/x",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "markhor://chat/x",
        ] {
            assert!(!allowed(text), "{text}");
        }
    }
}
