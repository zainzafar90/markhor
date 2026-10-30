# Markhor WKWebView run: webkit-gate

Run 2026-10-25T15:00:50.136Z on commit `793b65a+dirty`, macOS 26.5.1 (Darwin 25.5.0), Apple M4 Pro, 14 cores. System WKWebView (the engine Tauri uses), a real window. **Non-blocking:** manual, never gates a merge.
iOS Simulator Safari: not run (no way to drive its page without Web Inspector automation).

| What | Target | WKWebView | Within target |
| --- | --- | --- | --- |
| S1 warm switch p95 | ≤ 100 ms | 27.0 ms | yes |
| S6 cold open, without snapshot (median of 3) | ≤ 800 ms | 101.0 ms | yes |
| S6 cold open, with snapshot (median of 3) | ≤ 400 ms | 50.0 ms | yes |
| S6 reopens painted from the IndexedDB snapshot | ≥ 1 | 0 of 3 | no |
| S7 warm switch p95, click at frame start | ≤ 16 ms | 19.0 ms | no |
| WebContent footprint, idle on the 50k chat | ≤ 700 MiB | 150.2 MiB | yes |
