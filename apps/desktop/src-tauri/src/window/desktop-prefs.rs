use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, Webview};

use crate::platform::shortcut::{parse_combo, swap_shortcut};
use crate::shell::settings::DesktopSettings;
use crate::shell::settings_update::update;
use crate::shell::state::Shell;
use crate::speech::commands::from_server_page;
use crate::window::nav::main_windows;

/* servers and tokens stay off this list */
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prefs {
    pub global_shortcut: Option<String>,
    pub confirm_quit: bool,
    pub quit_twice: bool,
    pub spellcheck: bool,
}

pub fn spellcheck_script(on: bool) -> String {
    format!("document.documentElement.spellcheck = {on};")
}

/* applies before first paint; empty when on */
pub fn init_script(on: bool) -> String {
    if on {
        return String::new();
    }

    format!(
        "addEventListener('DOMContentLoaded', () => {{ {} }});",
        spellcheck_script(false)
    )
}

fn of(settings: &DesktopSettings) -> Prefs {
    Prefs {
        global_shortcut: settings.global_shortcut.clone(),
        confirm_quit: settings.confirm_quit,
        quit_twice: settings.quit_twice,
        spellcheck: settings.spellcheck,
    }
}

/* blank means off; anything else must parse */
pub fn clean(prefs: Prefs) -> Result<Prefs, String> {
    let global_shortcut = prefs
        .global_shortcut
        .map(|combo| combo.trim().to_owned())
        .filter(|combo| !combo.is_empty());

    if let Some(combo) = &global_shortcut {
        parse_combo(combo)?;
    }

    Ok(Prefs {
        global_shortcut,
        ..prefs
    })
}

/* unreadable file: the default, on */
pub fn spellcheck_on<R: tauri::Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Shell>()
        .and_then(|shell| read(&shell).ok())
        .is_none_or(|prefs| prefs.spellcheck)
}

pub fn read(shell: &Shell) -> Result<Prefs, String> {
    crate::shell::settings::load(&shell.settings_path).map(|loaded| of(&loaded))
}

fn show_spellcheck(app: &AppHandle, on: bool) {
    for window in main_windows(app) {
        let sent = window.eval(spellcheck_script(on));

        crate::window::main::report(&window, "set spellcheck", sent);
    }
}

/* shortcut first: a taken key saves nothing */
pub fn write(app: &AppHandle, wanted: Prefs) -> Result<Prefs, String> {
    let wanted = clean(wanted)?;
    let path = app.state::<Shell>().settings_path.clone();
    let before = read(&app.state::<Shell>())?;

    swap_shortcut(
        app,
        before.global_shortcut.as_deref(),
        wanted.global_shortcut.as_deref(),
    )?;

    let saved = update(&path, |loaded| {
        loaded.global_shortcut = wanted.global_shortcut.clone();
        loaded.confirm_quit = wanted.confirm_quit;
        loaded.quit_twice = wanted.quit_twice;
        loaded.spellcheck = wanted.spellcheck;
        Ok(())
    });

    if let Err(error) = saved {
        if let Err(back) = swap_shortcut(
            app,
            wanted.global_shortcut.as_deref(),
            before.global_shortcut.as_deref(),
        ) {
            log::warn!("cannot restore the shortcut: {back}");
        }

        return Err(error);
    }

    show_spellcheck(app, wanted.spellcheck);
    Ok(wanted)
}

pub fn page_only(webview: &Webview, shell: &Shell) -> Result<(), String> {
    if from_server_page(webview, shell) {
        return Ok(());
    }

    Err("desktop settings change only from Markhor's own page".to_owned())
}

#[tauri::command]
pub fn desktop_prefs_read(webview: Webview, shell: State<'_, Shell>) -> Result<Prefs, String> {
    page_only(&webview, &shell)?;
    read(&shell)
}

#[tauri::command]
pub fn desktop_prefs_write(
    app: AppHandle,
    webview: Webview,
    shell: State<'_, Shell>,
    prefs: Prefs,
) -> Result<Prefs, String> {
    page_only(&webview, &shell)?;
    write(&app, prefs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs(shortcut: Option<&str>) -> Prefs {
        Prefs {
            global_shortcut: shortcut.map(str::to_owned),
            confirm_quit: true,
            quit_twice: false,
            spellcheck: true,
        }
    }

    #[test]
    fn blank_shortcut_turns_it_off_and_junk_is_refused() {
        assert_eq!(clean(prefs(Some("  "))), Ok(prefs(None)));
        assert_eq!(
            clean(prefs(Some(" Alt+Space "))),
            Ok(prefs(Some("Alt+Space")))
        );
        assert!(clean(prefs(Some("Space"))).is_err());
        assert!(clean(prefs(Some("Alt+Banana"))).is_err());
    }

    #[test]
    fn prefs_carry_no_server_or_token_fields() {
        let text = serde_json::to_string(&prefs(None)).expect("encodes");

        assert!(!text.contains("server") && !text.contains("token"));
        assert!(serde_json::from_str::<Prefs>(r#"{"keychain_tokens": true}"#).is_err());
    }

    #[test]
    fn spellcheck_off_injects_a_script_and_on_does_not() {
        assert_eq!(init_script(true), "");
        assert!(init_script(false).contains("spellcheck = false"));
    }
}
