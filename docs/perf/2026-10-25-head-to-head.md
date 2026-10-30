# Head-to-head: Markhor vs T3 vs Zeron (this Mac, 2026-10-25)

> **Correction (2026-10-25, later the same day).** The first sampler double-counted memory for apps with two or more
> processes: macOS `footprint` prints a "Summary Footprint" line after the per-process lines, and both were summed.
> Every multi-process number below the correction table (Zeron, T3, the Chrome and WebKit windows, the five-chat peaks)
> is about 2× too high; single-process numbers (Markhor's server) were fine. The sampler is fixed and the idle numbers were
> re-measured (`head-to-head/fixed/`, `remeasure-idle.sh`, median of the last 30 s, one run). The five-chat peaks were
> not re-run; halve them as a rough guide.

## Corrected idle footprint

| | Server or engine | UI | Total standalone | Extra if Chrome is already open |
|---|---|---|---|---|
| **Markhor, WebKit window (Tauri-style)** | 2.9 MiB | 157 MiB (empty WebKit window 70) | **~160 MiB** | — |
| **Markhor, Chrome** | 2.9 MiB | Chrome window 443 MiB (empty Chrome 367; page ≈ 76) | ~446 MiB | **~79 MiB** |
| **T3, Chrome** | 269 MiB | Chrome window 813 MiB (page ≈ 446) | ~1,082 MiB | **~715 MiB** |
| **Zeron, native** | — | — | **~218 MiB** (UI + engine) | — |

So a Tauri build of Markhor idles below Zeron (≈160 vs ≈218 MiB), and far below T3. The agent-session findings (T3 and
Zeron keep each chat's Claude process and its MCP servers warm for 30 minutes; Markhor's warm chats are capped) are
unaffected by the counting bug, but their GB figures were double-counted too.

Same Mac, same agent (Claude Code, Opus 5.5), same prompt ("Explain this repository's structure in about 300
words.") in the same project (a copy of dtolnay/semver). Plan: `2026-10-25-head-to-head-plan.md`. Raw CSVs and the
sampler are in `head-to-head/`.

Builds: Markhor `main` release build; T3 v0.1.2 (server + web); Zeron v0.2.122 (native). Both downloads matched
GitHub's checksums. Memory is macOS physical footprint (what Activity Monitor calls Memory), summed over each app's
whole process tree, sampled every 2–3 s.

## Results

| | Markhor | T3 | Zeron |
|---|---|---|---|
| Idle, app only | server **3.4 MiB** | server **465 MiB** | **361 MiB** (UI + engine) |
| Browser tab (whole Chrome window / over an empty Chrome) | 667 / ~45 MiB | 1,065 / ~443 MiB | native, no browser |
| One chat, send to finished | 23 s | 25 s | not timed (sent by hand) |
| Five chats at once | all done in 18–25 s | all done in 20–27 s | not timed |
| During five chats, app only | server peak **9.9 MiB**, CPU 0.6% avg | not measured cleanly (see notes) | peak **966 MiB**, CPU 8.9% avg |
| After the chats, app only | **9.4 MiB** | **553 MiB** | **392 MiB** |
| After the chats, everything incl. agents | **9.4 MiB**, 0 Claude processes | **9.9 GB**, 89 processes, 12 Claude | **9.2 GB**, 72 processes, 5 Claude |
| Agent sessions after a turn | end with the turn | kept warm 30 min (`ProviderSessionManager.ts:56`, up to 4 h pinned) | kept warm 30 min (`sessions.rs:3768`) |

## What it means

- **Markhor is by far the lightest.** Its server stays under 10 MiB with five chats streaming, and nothing is left
  running between turns. In a browser you already have open, a Markhor tab costs about 45 MiB.
- **T3 and Zeron trade memory for follow-up speed.** Both keep each chat's Claude process, and every MCP server it
  starts, alive for 30 minutes so the next message needs no restart. With this Mac's six configured MCP servers that is
  roughly 0.7–1.8 GB per recent chat. Markhor pays a process start and session resume on every turn instead.
- **Time per answer was the same** for Markhor and T3 (Claude itself dominates).
- **Zeron's native UI is lighter than T3's web stack,** but its idle footprint (361 MiB) is still about 7× a Markhor
  tab plus server.

## Idea this suggests for Markhor

Keep only the open chat's agent warm for a short window (say 2–5 minutes) to cut follow-up latency, instead of
every chat for 30 minutes. Measure the follow-up first-reply time before and after.

## Caveats

- Browser numbers swing with Chrome's background throttling; treat them as rough. Server numbers are steady.
- T3's server samples during the five-chat run included its Claude processes by mistake (my filter missed its
  `claude --output-format` command line), so only its idle and after-run app numbers are clean.
- Zeron's prompts were sent by hand, so it has no timing. Its first attempt ran on another host; the second ran here.
- Zeron counts its per-chat `Zeron Engine mcp` helper with the app during the run.
- Per-chat agent memory depends on the user's MCP configuration; this Mac has six servers configured.
- One run each; no repeats.

## Follow-up: Markhor in a WebKit window (what a Tauri build would use)

A minimal WKWebView window (`head-to-head/webview-host.swift`, the engine Tauri uses on macOS) loading the same Markhor
build. Memory is the window's process plus the WebKit helpers it started (GPU, Networking, WebContent), median of the
last 20 s; Markhor's server adds 3–10 MiB on top.

| | Idle | During five streaming chats | After |
|---|---|---|---|
| Empty WebKit window | 140 MiB | — | — |
| **Markhor in a WebKit window** | **303 MiB** | peak 660 MiB | 345 MiB |
| Markhor in its own Chrome window | 667 MiB | peak 1,281 MiB | — |
| Zeron (native, app only) | 361 MiB | peak 966 MiB | 392 MiB |

So a Tauri-style build would roughly halve Markhor's desktop footprint compared with a dedicated Chrome window and sit a
little under Zeron at idle. Smoothness and input latency were not measured; that is the next benchmark. One run each.
