use std::path::Path;

use markhor_contract::acp_agent::AcpAgentId;

use crate::acp_init::AuthMethod;

const NAME_CAP: usize = 80;

fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(NAME_CAP)
        .collect()
}

/* antigravity signs in from Markhor, with no CLI */
pub fn sign_in_text(
    id: &AcpAgentId,
    label: &str,
    command: &Path,
    methods: &[AuthMethod],
) -> String {
    match id.as_str() {
        "antigravity" => format!("Sign in to {} from the Agents page.", clean(label)),
        _ => sign_in_message(label, command, methods),
    }
}

/* list methods; never call authenticate */
pub fn sign_in_message(label: &str, command: &Path, methods: &[AuthMethod]) -> String {
    let mut lines = vec![format!("Sign in to {}.", clean(label))];

    for method in methods {
        let name = clean(&method.name);

        match &method.terminal_args {
            Some(args) => {
                let args: Vec<String> = args.iter().map(|arg| clean(arg)).collect();
                let run = format!("{} {}", command.display(), args.join(" "));

                lines.push(format!("- {name}: run `{}` in a terminal", run.trim_end()));
            }
            None => lines.push(format!("- {name}: sign in with the agent's own CLI")),
        }
    }

    lines.join("\n")
}

#[cfg(test)]
#[path = "acp-auth-tests.rs"]
mod tests;
