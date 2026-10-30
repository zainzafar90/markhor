use std::env;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    Interactive,
    Cold,
    Switch,
    Scroll,
    Stream,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub base_url: String,
    pub token: String,
    pub chats: [String; 2],
    pub script: Script,
    pub run_seconds: u64,
}

fn required(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{name} is not set"))
}

fn parse_script(text: &str) -> Result<Script, String> {
    match text {
        "" | "interactive" => Ok(Script::Interactive),
        "cold" => Ok(Script::Cold),
        "switch" => Ok(Script::Switch),
        "scroll" => Ok(Script::Scroll),
        "stream" => Ok(Script::Stream),
        other => Err(format!(
            "SPIKE_SCRIPT {other:?} is not cold|switch|scroll|stream"
        )),
    }
}

/* ids go into URL paths unescaped */
fn is_chat_id(text: &str) -> bool {
    !text.is_empty() && text.len() <= 64 && text.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn parse_chats(text: &str) -> Result<[String; 2], String> {
    let ids: Vec<&str> = text.split(',').map(str::trim).collect();

    match ids.as_slice() {
        [a, b] if is_chat_id(a) && is_chat_id(b) => Ok([(*a).to_owned(), (*b).to_owned()]),
        _ => Err("MARKHOR_CHATS must be two conversation ids, comma separated".to_owned()),
    }
}

fn parse_base_url(text: &str) -> Result<String, String> {
    let trimmed = text.trim_end_matches('/');

    if !trimmed.starts_with("http://") {
        return Err("MARKHOR_URL must be an http:// origin (the spike has no TLS)".to_owned());
    }

    Ok(trimmed.to_owned())
}

pub fn load() -> Result<Config, String> {
    let token = required("MARKHOR_TOKEN")?;

    if token.is_empty() || !token.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("MARKHOR_TOKEN must be non-empty and alphanumeric".to_owned());
    }

    let run_seconds = match env::var("SPIKE_SECONDS") {
        Ok(text) => text
            .parse()
            .map_err(|_| "SPIKE_SECONDS must be a whole number")?,
        Err(_) => 30,
    };

    Ok(Config {
        base_url: parse_base_url(&required("MARKHOR_URL")?)?,
        token,
        chats: parse_chats(&required("MARKHOR_CHATS")?)?,
        script: parse_script(&env::var("SPIKE_SCRIPT").unwrap_or_default())?,
        run_seconds,
    })
}
