use std::path::Path;

/* from Zeron comet/crates/preview/src/discovery.rs: whole arguments only */
const AUTH_WORDS: &[&str] = &[
    "login",
    "auth",
    "authenticate",
    "signin",
    "sign-in",
    "sso",
    "oauth",
    "oauth2",
];

/* a login callback is not a dev server, and must not be probed */
pub fn is_authentication_command(args: &[String]) -> bool {
    args.iter()
        .skip(1)
        .take_while(|arg| arg.as_str() != "--")
        .any(|arg| AUTH_WORDS.contains(&arg.as_str()))
}

/* an agent's private server answers HTTP but is not a page */
pub fn is_agent_server(args: &[String]) -> bool {
    let named = |arg: &String| {
        Path::new(arg)
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == "opencode")
    };

    args.iter().any(named) && args.iter().any(|arg| arg == "serve")
}

/* the chip text; process arguments themselves are never shown */
pub fn label(args: &[String]) -> &'static str {
    for (needle, name) in [("vite", "vite"), ("next", "next"), ("astro", "astro")] {
        let hit = args
            .iter()
            .map(|arg| arg.to_lowercase())
            .any(|arg| Path::new(&arg).file_stem().and_then(|s| s.to_str()) == Some(needle));

        if hit {
            return name;
        }
    }

    "web"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn login_commands_are_never_probed() {
        for parts in [
            &["gh", "auth", "login"][..],
            &["/usr/bin/infisical", "login"],
            &["aws", "sso", "login"],
            &["cli", "oauth2"],
            &["cli", "sign-in"],
        ] {
            assert!(is_authentication_command(&args(parts)), "{parts:?}");
        }
    }

    #[test]
    fn dev_servers_that_mention_auth_in_a_path_still_count() {
        for parts in [
            &[][..],
            &["node", "/project/auth/server.js"],
            &["node", "/project/login.js"],
            &["server", "--auth", "--login-url=https://example.com/login"],
            &["infisical", "run", "--", "node", "server.js", "login"],
        ] {
            assert!(!is_authentication_command(&args(parts)), "{parts:?}");
        }
    }

    #[test]
    fn opencodes_private_server_is_not_a_preview() {
        let serve = args(&[
            "/usr/local/bin/opencode",
            "serve",
            "--port",
            "0",
            "--hostname",
            "127.0.0.1",
        ]);

        assert!(is_agent_server(&serve));
        assert!(!is_agent_server(&args(&["opencode", "run"])));
        assert!(!is_agent_server(&args(&["node", "serve.js"])));
    }

    #[test]
    fn the_label_names_the_framework_or_falls_back_to_web() {
        assert_eq!(label(&args(&["node", "/p/node_modules/.bin/vite"])), "vite");
        assert_eq!(label(&args(&["next", "dev"])), "next");
        assert_eq!(label(&args(&["python3", "-m", "http.server"])), "web");
        assert_eq!(label(&[]), "web");
    }
}
