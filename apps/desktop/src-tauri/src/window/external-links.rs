use tauri::Url;

pub fn may_open_outside(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https" | "mailto")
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
    fn editor_urls_go_through_the_editor_bridge_not_navigation() {
        for text in [
            "vscode://file/Users/me/app/src/a.ts:12:5",
            "cursor://file/Users/me/app/src/a.ts:12",
            "zed://file/Users/me/app/src/a.ts:12:5",
            "vscode://vscode-remote/ssh-remote+vps/home/me/app/a.ts:3:1",
            "cursor://vscode-remote/ssh-remote+vps/home/me/app/a.ts:3:1",
            "zed://ssh/vps/home/me/app/a.ts",
        ] {
            assert!(!allowed(text), "{text}");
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
            "vscode://file/Users/me/a.ts?windowId=_blank",
            "zed://file/Users/me/a.ts#frag",
            "vscode://vscode-remote/wsl+Ubuntu/home/me/a.ts",
            "vscode://vscode-remote/dev-container+abc/work/a.ts",
            "jetbrains://gateway/x",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "markhor://chat/x",
        ] {
            assert!(!allowed(text), "{text}");
        }
    }
}
