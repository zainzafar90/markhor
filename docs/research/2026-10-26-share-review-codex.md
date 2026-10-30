NO-GO

- **P1 — Recognizable credentials survive redaction.** [share-redact.rs:15](crates/server/src/share/share-redact.rs:15). Markdown-wrapped `sk-ant-…` keys and URLs containing `#token=…` or `?access_token=…` survive with zero values hidden. The scanner checks whole space-delimited words; the Git fallback only removes URL userinfo and selected token prefixes. **Fix:** recognize credentials inside Markdown and URL fields, with regression cases for both export formats.

- **P2 — Rewound text leaks through the title.** [share-export.rs:46](crates/server/src/share/share-export.rs:46). Rewinding the first turn removes its blocks but preserves the automatic title copied from that prompt. Exporting later still includes that text in the heading, HTML title and filename. **Fix:** use a neutral title when its automatic source message is excluded.

- **P2 — Saving can export a different snapshot than previewed.** [use-share-export.ts:77](apps/web/src/share/use-share-export.ts:77). Above 200 turns, Copy/Download/Share fetches the chat again. Agent output or changes from another device can therefore enter the file after preview inspection, without another preview. **Fix:** retain the redacted snapshot behind the preview and export it, or reject changed revisions and require another preview.

- **P2 — Outside-folder paths remain in exported text.** [share-redact.rs:31](crates/server/src/share/share-redact.rs:31). Only the server’s home prefix is replaced. Replies, selected output and default tool lines such as `Ran cat /srv/private/customer-notes.txt` retain outside paths, violating B4. **Fix:** pass the chat folder into the shared sanitizer and apply the outside-path policy across every exported text field.

- **P2 — Preview cost is unbounded by its displayed range.** [share-read.rs:61](crates/server/src/share/share-read.rs:61), [share-export.rs:85](crates/server/src/share/share-export.rs:85). Every request loads all blocks and receipts, including excluded content, then builds/redacts the entire export before truncating the preview. Composition runs outside reader admission, without cancellation or an export concurrency bound. Repeated requests or option changes can accumulate expensive work. **Fix:** bound export admission and bytes, filter reads early, and support cancellation through composition.

- **P2 — S55 replaces the specified size gate.** [bench-gates-share.ts:31](tools/bench/src/bench-gates-share.ts:31). The required ≤5 MiB check becomes ≤1.05× stored text; the committed report consequently labels a 16.4 MiB export passing. Recording debt does not satisfy the acceptance criterion or authorize weakening it. **Fix:** restore the absolute gate, or obtain an explicit specification change.

- **P3 — Git redactions are undercounted and unhighlighted.** [share-redact.rs:25](crates/server/src/share/share-redact.rs:25). Two Markdown-wrapped Git tokens handled by the fallback become `*** ***`, but increment `hidden` only once. Neither replacement receives the preview’s `[redacted]` highlighting. **Fix:** return a count per replacement and use the standard marker.

Confidence: **94%** from source tracing and standalone scanner probes. No active-HTML sink or authorization bypass found in the reviewed paths. Application tests, build and browser checks were not run; no files changed.

