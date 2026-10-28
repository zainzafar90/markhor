use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow};

use crate::server::origin::{chat_url, origin_of};
use crate::shell::state::Shell;
use crate::window::main::{focus, open_window, shows_server, windows};

fn main_number(label: &str) -> Option<u32> {
    label.strip_prefix("main-")?.parse().ok()
}

/* previews are never navigated; oldest window first */
pub fn main_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    let mut list: Vec<(u32, WebviewWindow)> = windows(app)
        .into_iter()
        .filter_map(|window| Some((main_number(window.label())?, window)))
        .collect();

    list.sort_by_key(|(number, _)| *number);
    list.into_iter().map(|(_, window)| window).collect()
}

fn load(window: &WebviewWindow, target: Url, origin: &str) -> Result<(), String> {
    window
        .navigate(target)
        .map_err(|error| format!("cannot load {origin}: {error}"))
}

fn followers_of(labels: &[String], one_use: bool) -> Vec<String> {
    if one_use {
        labels.iter().skip(1).cloned().collect()
    } else {
        Vec::new()
    }
}

/* one-use link: one main window */
pub fn show_server(app: &AppHandle, target: Url, one_use: bool) -> Result<(), String> {
    let origin = origin_of(target.as_str())?;
    let list = main_windows(app);
    let labels: Vec<String> = list
        .iter()
        .map(|window| window.label().to_owned())
        .collect();

    app.state::<Shell>().lock().pair_followers = followers_of(&labels, one_use);

    let Some(first) = list.first() else {
        let window = open_window(app, WebviewUrl::External(target))?;

        focus(&window);
        return Ok(());
    };

    if one_use {
        load(first, target, &origin)?;
        focus(first);
        return Ok(());
    }

    for window in list.iter().filter(|window| !shows_server(window, &origin)) {
        load(window, target.clone(), &origin)?;
    }

    Ok(())
}

pub fn load_followers(app: &AppHandle, origin: &str) {
    let labels = std::mem::take(&mut app.state::<Shell>().lock().pair_followers);

    if labels.is_empty() {
        return;
    }

    let result = chat_url(origin, None).and_then(|url| {
        main_windows(app)
            .iter()
            .filter(|window| labels.iter().any(|label| label == window.label()))
            .try_for_each(|window| load(window, url.clone(), origin))
    });

    if let Err(error) = result {
        log::warn!("{error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_main_labels_count_as_main_windows() {
        assert_eq!(main_number("main-3"), Some(3));
        assert_eq!(main_number("preview-3"), None);
        assert_eq!(main_number("main-"), None);
        assert_eq!(main_number("main-x"), None);
    }

    #[test]
    fn a_one_use_link_leaves_the_other_windows_waiting() {
        let labels = ["main-1".to_owned(), "main-2".to_owned()];

        assert_eq!(followers_of(&labels, true), ["main-2"]);
        assert!(followers_of(&labels, false).is_empty());
        assert!(followers_of(&[], true).is_empty());
    }
}
