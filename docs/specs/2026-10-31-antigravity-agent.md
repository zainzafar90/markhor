# Antigravity as an ACP agent

2026-10-31. Notes on what was built, why, and what is and is not verified. Sources: Zeron `crates/harness`
(`acp/mod.rs`, `acp/antigravity_paths.rs`, `archive_install.rs`), T3 Code `docs/user/providers-antigravity.md`,
the ACP registry manifest for `antigravity-acp` (fetched 2026-10-31).

## What it does
- Install is one explicit action (Settings > Agents, or the setup Agents step). Listing, detecting and
  `markhor acp add` never download.
- Download: only the pinned `dl.google.com` URL for this platform, one request, 30 s connect, 60 s stall,
  30 min total, 768 MiB cap. Sha-256 is checked while streaming; a mismatch, short or stalled body is refused.
- Unpack: into a staging folder under `<data>/agents/antigravity/`, no links or escaping paths, 4096 entries,
  2 GiB cap. Nothing is executable until the checksum, unpack and entry check pass. The staging folder is
  renamed to `current/` (the old one is moved aside first and restored if the swap fails). The marker file is
  written last, so a killed install never reads as installed. A cancel leaves nothing behind.
- Launch: `<data>/agents/antigravity/current/agy_acp_server.par` (plus `--uid=` on Linux), no shell, env cleared
  except the base list and `GEMINI_HOME`. `acp-agents.json` gets the entry when the install ends, so the next
  start lists it.
- Sign-in: a short-lived agent process in an empty Markhor folder gets `initialize`, then `authenticate` with the
  advertised `oauth-personal` method. The agent opens the browser and keeps the token; Markhor waits up to 330 s
  and never sees it. Cancel kills the process.
- Status: Signed out or Ready comes from asking the agent (`initialize`, `session/new`: auth required means signed
  out). It is cached 30 s and never reads the agent's settings or credentials.
- Settings path: a set `GEMINI_HOME` must be absolute, so sign-in (empty folder) and chats (project folder) see the
  same settings. Zeron anchors the launch folder; Markhor refuses a relative value instead.

## Why this design
- Zeron pins a digest per platform and installs only on an explicit Settings action: kept. Its sha-512 pins are for
  1.2.1 and third-hand; the ACP registry (Google's own manifest) now lists 1.4.5 with sha-256, so those are pinned
  instead. T3 downloads from the registry at run time with an optional checksum: not used.
- T3 signs in through ACP `authenticate` and can paste a return URL for remote servers: Markhor ports the
  `authenticate` part only. A remote server has no browser for the agent; see below.
- The wave-6 spec said "no downloads" (B1) and "never call `authenticate`" (B7). This work supersedes both for
  Antigravity only, because the person asks for each. Every other ACP agent is unchanged.

## Verified (tests, no network, fake ACP server and local zip)
- Checksum mismatch, truncated body, stalled body, cancel, oversize archive, oversize unpack, escaping path,
  missing entry: refused, no file left. Re-install replaces whole; a failed re-install keeps the old one.
- Unsupported platform is named and nothing is created. Listing an uninstalled agent creates nothing.
- Install then signed out, sign-in then ready, already signed in reads ready, abandoned sign-in ends signed out
  without a problem, relative `GEMINI_HOME` refuses sign-in, `markhor acp add antigravity` needs an install.
- The wire view round-trips against a shared fixture on both sides. The row logic is unit tested.
- Registry manifest (read 2026-10-31): version 1.4.5, `dl.google.com` URLs, sha-256, Linux `--uid=` argument.

## Not verified
- The real download and the real archive layout. The entry is assumed at the zip root; T3 says a
  `localharness_external` helper must sit next to it at the same version.
- That 1.4.5 answers `initialize` with protocol version 1. T3's recorded 1.1.1 reply says 2; Markhor requires 1 and
  would fail the first turn with "speaks ACP version 2".
- That `oauth-personal` is advertised by 1.4.5 (seen in T3's 1.1.1 fixture and Zeron's default), and that the agent
  opens a browser from the cleared environment (no `DISPLAY`, `BROWSER`). A headless or remote server cannot sign in
  from Markhor today.
- That `session/new` in an empty folder is free of side effects for the agent. Linux, and the pins other than the
  macOS Apple Silicon one, were not run.
- The pages in a browser. The chat header and model picker still show the generic ACP mark, and the iOS and
  Android marks are added but no screen picks them yet (the core exposes the kind, not the ACP agent id).
- A signed-in agent is only listed in the picker after a server restart. Install does not hot-add it.
- A mid-install server stop leaves a `.stage-*` folder; the next install sweeps it.

## Try it
Start the server, open Settings > Agents (or the setup Agents step), choose Install, wait for Signed out, choose
Sign in with Google and finish in the browser on the server's computer, then restart the server and start a chat
with Antigravity. Expect to read the first-turn error text if the protocol point above bites.
