/* the Tauri webview injects one of these before the page runs */
export function insideTauri(): boolean {
  return "__TAURI_INTERNALS__" in globalThis || "__TAURI__" in globalThis;
}
