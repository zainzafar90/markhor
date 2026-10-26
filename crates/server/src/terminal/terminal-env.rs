use std::ffi::OsString;

/* what the server decides; the client sends none of it */
pub struct EnvSpec {
    pub project_root: String,
    pub folder: String,
    pub origin: String,
}

pub fn shell_env(server: Vec<(OsString, OsString)>, spec: &EnvSpec) -> Vec<(OsString, OsString)> {
    let mut env: Vec<(OsString, OsString)> = server
        .into_iter()
        .filter(|(name, _)| !is_replaced(&name.to_string_lossy()))
        .collect();
    let mut set = |name: &str, value: &str| env.push((name.into(), value.into()));

    set("TERM", "xterm-256color");
    set("COLORTERM", "truecolor");
    set("ZENRO_PROJECT_ROOT", &spec.project_root);
    set(zenro_contract::agent_mcp::ORIGIN_VAR, &spec.origin);

    if spec.folder != spec.project_root {
        set("ZENRO_WORKTREE_PATH", &spec.folder);
    }

    env
}

fn is_replaced(name: &str) -> bool {
    name.starts_with("ZENRO_") || matches!(name, "TERM" | "COLORTERM" | "NO_COLOR")
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    fn pair(name: &str, value: &str) -> (OsString, OsString) {
        (OsString::from(name), OsString::from(value))
    }

    fn spec() -> EnvSpec {
        EnvSpec {
            project_root: "/work/app".to_owned(),
            folder: "/work/app".to_owned(),
            origin: "chat-1".to_owned(),
        }
    }

    fn value<'a>(env: &'a [(OsString, OsString)], name: &str) -> Option<&'a OsString> {
        env.iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    #[test]
    fn zenros_own_variables_never_reach_the_shell() {
        let env = shell_env(
            vec![pair("ZENRO_TOKEN", "secret"), pair("ZENRO_ANY", "x")],
            &spec(),
        );

        assert!(value(&env, "ZENRO_TOKEN").is_none());
        assert!(value(&env, "ZENRO_ANY").is_none());
    }

    #[test]
    fn the_login_path_and_home_come_from_the_server() {
        let env = shell_env(vec![pair("PATH", "/bin"), pair("HOME", "/home/z")], &spec());

        assert_eq!(value(&env, "PATH"), Some(&OsString::from("/bin")));
        assert_eq!(value(&env, "HOME"), Some(&OsString::from("/home/z")));
    }

    #[test]
    fn terminal_type_and_colour_are_set_over_whatever_the_server_has() {
        let env = shell_env(vec![pair("TERM", "dumb"), pair("NO_COLOR", "1")], &spec());

        assert_eq!(value(&env, "TERM"), Some(&OsString::from("xterm-256color")));
        assert_eq!(value(&env, "COLORTERM"), Some(&OsString::from("truecolor")));
        assert!(value(&env, "NO_COLOR").is_none());
    }

    #[test]
    fn the_chat_marker_and_project_root_are_set() {
        let env = shell_env(vec![pair("ZENRO_ORIGIN", "forged")], &spec());

        assert_eq!(value(&env, "ZENRO_ORIGIN"), Some(&OsString::from("chat-1")));
        assert_eq!(
            value(&env, "ZENRO_PROJECT_ROOT"),
            Some(&OsString::from("/work/app"))
        );
        assert!(value(&env, "ZENRO_WORKTREE_PATH").is_none());
    }

    #[test]
    fn a_worktree_folder_is_named_when_it_differs_from_the_root() {
        let mut spec = spec();

        spec.folder = "/work/app-wt".to_owned();

        let env = shell_env(vec![], &spec);

        assert_eq!(
            value(&env, "ZENRO_WORKTREE_PATH"),
            Some(&OsString::from("/work/app-wt"))
        );
    }
}
