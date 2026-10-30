# Overnight report, 2026-10-25

Everything is merged locally on `main`. **Nothing is pushed**: 191 commits since the last push (`9423f88`).
Checks on `main`: Rust 636 tests pass, web 608 tests pass, lint/format/build clean, no file over 200 lines.
Speed bench: 27 of 27 gates pass.

## Decisions waiting on you

1. **Push `main` to GitHub?** It's 191 commits, including database versions 11 and 12 (both migrate on start).
   - Update the Mac and the VPS together. The web app rejects any reply field it doesn't know (decision 3).
2. **Codex default sandbox.** Markhor starts Codex read-only, so every Codex write asks for approval.
   - The alternative is `workspace-write`: writes inside the chat's folder are allowed, the way Codex itself defaults.
3. **Web readers and new fields.** Two options:
   - Let readers ignore unknown added fields, so an old tab survives a server update.
   - Keep them strict and always update both hosts together.
4. **Process containment (all agents).** Crash-restart cleanup still has a tiny window between its check and the signal.
   - The real fix is one cgroup per run on Linux.
   - It's a design step; worth it only if you want that guarantee.
5. **Still pending from before:**
   - Turn on the agent sandbox?
   - Rotate the old token that was in the journal logs.
   - Pair the Mac.

## What got built

- **⌘K command palette:** navigate to any chat, project or action.
  - It ranks 10,000 chats in under 150 ms.
  - Back and Close buttons work on the phone, and IME typing works.
- **Themes:** 12 named palettes and VS Code theme import.
  - A saved theme doesn't flash on load.
  - Settings now scrolls.
- **Model picker per chat:** pick in the composer, or with ⌘K "Switch model".
  - It's instant, and a send never waits for the save.
  - The server refuses a stale save, so two tabs can't overwrite each other.
  - "Default" now really resets the model in Claude, Codex and OpenCode.
- **Usage and limits page** (⌘K "Usage and limits"):
  - Limit windows with their reset times, and token use by agent and model.
  - Partial totals are marked "≥".
  - "Unknown" is never shown as 0.
- **Per-chat token use** in the session panel.
- **pi as a fourth agent.** It has had three review rounds. The final design:
  - pi only ever signals its own process group, and only while it still holds pi's process ID.
  - Background processes that a tool starts are left running, like Claude Code and Codex do with theirs.
- **Streaming Markdown:**
  - No shrink.
  - Code blocks only close on a matching fence.
  - Link titles render correctly.
  - The finished text is parsed again once the reply ends.
- **Error masking:** cookies, auth headers and quoted secrets are hidden. Token counts stay visible.
- **Scroll while streaming:**
  - New text no longer covers the "Working" line for a frame.
  - No 90 px jump right after Send.
  - A full rewrap no longer stops following.
  - Checked by hand: 0 of 481 frames off from Send; scrolling up holds still (0 px drift).
  - New bench probes read the layout at paint time.

Every merge got a Codex `gpt-6.1-sol` max review, run in parallel. Every finding was either fixed or logged in
`docs/problems-log.md`, which has 26 open rows.

## Orchestration pilot (round 4, the first valid round)

| Arm | Accepted | Cost per accepted change | Median time | First reply |
|---|---|---|---|---|
| Claude alone | 9 / 10 | $0.93 | 3.5 min | 26 s |
| Codex alone | 8 / 10 | $0.32 | 2.3 min | 2.9 s |
| Handoff (Claude then Codex) | 9 / 10 | $0.90 | 3.3 min | 28 s |
| Review (Codex reviews Claude) | 9 / 10 | $1.32 | 4.5 min | 26 s |

- **Neither orchestration arm wins.** Handoff equals Claude alone, so the pilot rule stops it. Review costs 1.4× for the same quality.
- **Codex alone is about a third of the cost and about twice as fast,** with one fewer accept. Ten tasks can't separate that.
- **Rounds 1–3 were invalid.** The bench's auto-approver treated code comments and API routes as paths, so it blocked Codex's writes.
- Full report: `docs/perf/2026-10-25-orchestration-pilot-r4.md`.

## Not verified live

- No live Claude, Codex, OpenCode or pi turns were run for the new model picker, the Default reset, usage limits or pi.
- Browser checks used mock mode only.
- Touch and iOS momentum scrolling were not tested.
- Logged, not fixed: the view may not stay pinned when the composer grows.
- pi has not run on Linux, and real process-ID reuse was never exercised.
