use markhor_contract::env_names::is_reserved;
use serde_json::Value;

const MAX_ENTRIES: usize = 64;
const MAX_NAME: usize = 128;
const MAX_VALUE: usize = 4096;

fn name_problem(name: &str) -> Option<&'static str> {
    let mut chars = name.chars();
    let first_ok = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');

    if name.len() > MAX_NAME || !first_ok || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Some("is not a valid variable name");
    }

    let held = is_reserved(name)
        || matches!(
            name,
            "PATH"
                | "TERM"
                | "COLORTERM"
                | "NO_COLOR"
                | "NODE_OPTIONS"
                | "GIT_SSH_COMMAND"
                | "GIT_ASKPASS"
                | "SSH_ASKPASS"
                | "BASH_ENV"
                | "ENV"
                | "PYTHONSTARTUP"
                | "PERL5OPT"
                | "RUBYOPT"
        )
        || name.starts_with("LD_")
        || name.starts_with("DYLD_");

    held.then_some("is reserved and cannot be set here")
}

/* absent env key: no variables */
pub fn parse_env(text: &str) -> Result<Vec<(String, String)>, String> {
    let Ok(Value::Object(top)) = serde_json::from_str::<Value>(text) else {
        return Ok(Vec::new());
    };
    let Some(env) = top.get("env") else {
        return Ok(Vec::new());
    };
    let Value::Object(map) = env else {
        return Err("markhor.json: env must be an object of NAME: value".to_owned());
    };

    if map.len() > MAX_ENTRIES {
        return Err(format!(
            "markhor.json: env has more than {MAX_ENTRIES} entries"
        ));
    }

    map.iter()
        .map(|(name, value)| {
            if let Some(problem) = name_problem(name) {
                return Err(format!("markhor.json: env name {name:.40} {problem}"));
            }

            match value.as_str() {
                Some(text) if text.len() <= MAX_VALUE && !text.contains('\0') => {
                    Ok((name.clone(), text.to_owned()))
                }
                _ => Err(format!(
                    "markhor.json: env {name} must be text under {MAX_VALUE} bytes"
                )),
            }
        })
        .collect()
}
