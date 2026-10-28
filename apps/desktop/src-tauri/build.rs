fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "shell_page_token",
        "shell_first_rows",
        "local_state",
        "local_retry",
        "local_start",
        "local_connect",
        "shell_server_offer",
        "shell_switch_server",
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
    ]);

    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .unwrap_or_else(|error| panic!("tauri build failed: {error:#}"));
}
