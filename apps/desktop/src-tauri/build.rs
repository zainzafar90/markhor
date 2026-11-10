fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "shell_page_token",
        "shell_first_rows",
        "shell_global_shortcut",
        "local_state",
        "local_retry",
        "local_start",
        "local_connect",
        "dictation_start",
        "dictation_stop",
        "dictation_cancel",
        "dictation_languages",
        "dictation_open_settings",
        "speech_speak",
        "speech_pause",
        "speech_resume",
        "speech_stop",
        "preview_pop_out",
        "folder_reveal",
        "editor_open",
        "shell_shortcuts_read",
        "shell_shortcuts_write",
        "shell_shortcuts_hydrate",
        "desktop_prefs_read",
        "desktop_prefs_write",
        "updater_state",
        "updater_check",
        "updater_install",
        "updater_restart",
        "mobile_pair",
        "mobile_page_token",
        "mobile_store_token",
        "haptic",
    ]);

    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .unwrap_or_else(|error| panic!("tauri build failed: {error:#}"));
}
