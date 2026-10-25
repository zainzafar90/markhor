fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "shell_page_token",
        "shell_first_rows",
        "local_state",
        "local_retry",
        "local_start",
        "local_connect",
    ]);

    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands))
        .unwrap_or_else(|error| panic!("tauri build failed: {error:#}"));
}
