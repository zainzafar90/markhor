use tauri::Url;

use crate::server::choice::{Candidate, candidates};
use crate::server::launchd::launchd_origin;
use crate::server::origin::origin_of;
use crate::shell::settings::{DesktopSettings, SavedServer};

const NAME_MAX_CHARS: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Offer {
    Current,
    Known { name: String },
    New,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    pub origin: String,
    pub label: String,
    pub checked: bool,
}

/* host may exceed the name limit */
pub fn default_name(origin: &str) -> String {
    Url::parse(origin)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_else(|| origin.to_owned())
        .chars()
        .take(NAME_MAX_CHARS)
        .collect()
}

pub fn known_servers(settings: &DesktopSettings, launchd: Option<String>) -> Vec<Candidate> {
    candidates(None, launchd, &settings.servers)
}

pub fn known_now(settings: &DesktopSettings) -> Vec<Candidate> {
    let launchd = settings.use_launchd_agent.then(launchd_origin).flatten();

    known_servers(settings, launchd)
}

pub fn menu_entries(known: &[Candidate], current: Option<&Candidate>) -> Vec<MenuEntry> {
    let mut list: Vec<&Candidate> = known.iter().collect();

    if let Some(current) = current
        && !list.iter().any(|item| item.origin == current.origin)
    {
        list.push(current);
    }

    list.into_iter()
        .map(|item| MenuEntry {
            origin: item.origin.clone(),
            label: format!("{} ({})", item.name, item.origin),
            checked: current.is_some_and(|current| current.origin == item.origin),
        })
        .collect()
}

pub fn offer(known: &[Candidate], current: Option<&str>, origin: &str) -> Offer {
    if current == Some(origin) {
        return Offer::Current;
    }

    match known.iter().find(|item| item.origin == origin) {
        Some(item) => Offer::Known {
            name: item.name.clone(),
        },
        None => Offer::New,
    }
}

/* refuse long names rather than clip */
pub fn clean_name(raw: Option<&str>, origin: &str) -> Result<String, String> {
    let name = raw.map(str::trim).filter(|name| !name.is_empty());

    let Some(name) = name else {
        return Ok(default_name(origin));
    };

    if name.chars().any(char::is_control) {
        return Err("the server name has control characters".to_owned());
    }

    if name.chars().count() > NAME_MAX_CHARS {
        return Err(format!(
            "the server name is longer than {NAME_MAX_CHARS} characters"
        ));
    }

    Ok(name.to_owned())
}

pub fn add_server(
    settings: &mut DesktopSettings,
    address: &str,
    name: Option<&str>,
) -> Result<String, String> {
    let origin = origin_of(address)?;

    if let Some(saved) = settings
        .servers
        .iter()
        .find(|saved| origin_of(&saved.url).ok().as_deref() == Some(origin.as_str()))
    {
        return Ok(saved.name.clone());
    }

    let name = clean_name(name, &origin)?;

    settings.servers.push(SavedServer {
        name: name.clone(),
        url: origin,
    });
    Ok(name)
}

#[cfg(test)]
#[path = "server-list-tests.rs"]
mod tests;
