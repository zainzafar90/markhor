<p align="center">
  <img src="apps/web/public/icon-192.png" width="80" height="80" alt="Markhor app icon: a teal markhor head on black">
</p>

<h1 align="center">Markhor</h1>

<p align="center">Run Claude Code, Codex, OpenCode and more on your Mac or a server, then drive them from any browser, your phone included.</p>

<p align="center">
  <img src="docs/screenshots/deck-desktop.png" width="720" alt="Markhor on a Mac: five chats in the sidebar, one asking to restart Caddy, and a seven-step plan in progress">
</p>

## What it does

- **Every agent in one place.** Claude Code, Codex, OpenCode, pi, Cursor and any agent that speaks ACP (Hermes, Gemini
  CLI) run side by side. Each keeps its own login, billing, permissions and sessions.
- **Your phone answers for you.** When a run needs a decision, it shows up on your phone: tap **Allow** or **Deny**.
- **Nothing you send goes missing.** A message is never lost, sent twice or silently re-sent, even on a bad network.
- **Light on your machine.** The server uses 2.9 MiB of memory at rest and 9.9 MiB with five chats streaming.
- **Your Mac and a server, together.** Pair a VPS as well: its chats keep running while the Mac sleeps, and both show
  in one sidebar.

## Quick start

You need the [Tailscale](https://tailscale.com) app signed in, and at least one agent CLI on your `PATH` and logged
in: `claude`, `codex` or `opencode`.

1. Install it on macOS 13 or later, or on Linux (x86_64 or arm64). On Windows, run it inside WSL.

   ```bash
   curl -fsSL https://markhor.cc/install | sh -s -- --harness claude --harness codex
   ```

   Repeat `--harness` for each agent; the first is the default. On a Mac it also adds the menu bar app.
2. Open the `http://<tailscale-ip>:7420/#token=…` link it prints.
3. Follow **Welcome to Markhor**: pick a look, check your machines and agents, and add your first project.

When a new version is out, Markhor says **Markhor vX is out** with **What's new** and, on owner devices, **Update**,
and the menu bar app shows **Update available**. Update waits until no chat is running, then keeps your settings,
chats and pairings. Running the install command again does the same. Builds are published in
[markhor-releases](https://github.com/zainzafar90/markhor-releases/releases).

## Start a chat

1. Press **New chat** (<kbd>⌘</kbd> <kbd>N</kbd>). It opens in the project you are in, under **What should we work on?**
2. Pick the agent and model in the composer, say what you want, and send.
3. While it works, keep typing: the composer reads **Queue a follow-up…** and your message runs when the turn ends.
4. Press **Stop** (<kbd>Esc</kbd>) to end the turn early.

## Answer from your phone

<img src="docs/screenshots/approval-phone.png" width="260" align="right" alt="An approval on a phone: Codex asks to restart Caddy, with Deny, Allow this command for session and Allow buttons">

1. On your computer, open **Settings**, go to **Devices paired to this server** and press **Pair a new device**.
2. Name it, press **Create link**, and scan the QR code with your phone. The link works once, for 10 minutes.
3. On an iPhone, add the page to your Home Screen, open it, and paste the link into **Pairing link or token**.
   Pairing in Safari does not carry over to the Home Screen app.

When an agent wants to run a command or edit files, the chat shows **Waiting for you**. Tap **Allow**, **Deny**, or
**Allow this command for session**. To say no with a reason, type it and send.

<br clear="right">

<details>
<summary><b>Agents</b></summary>

`--harness` takes `claude`, `codex`, `opencode`, `pi`, `cursor` or `acp`. Each needs its CLI installed and logged
in; Markhor uses the agent's own login and never sees your credentials.

Agents that speak the Agent Client Protocol (Hermes, Gemini CLI and others) are added with `markhor acp add <id>`. A
known id such as `hermes` prints a suggested command and needs `--yes`; any other agent takes
`--command <binary> --arg <x>`. Restart the server, and the agent appears in the new-chat picker. `markhor acp list`
and `markhor acp remove <id>` manage the list. Markhor never installs these agents. Only Hermes's permission modes
are verified, so any other ACP agent runs only with Full access.

</details>

<details>
<summary><b>Devices from the command line</b></summary>

Every paired phone, browser or hub is a device. Commands use `~/.markhor`, the folder the service uses; pass
`--data-dir` only for a different one. The installed binary is `~/.local/bin/markhor`.

| Task | Command |
|---|---|
| Pair a new device (link works once, 10 min) | `markhor pair --host <host:port> --name <name>` |
| List devices (tokens never shown) | `markhor device list` |
| Rename one | `markhor device rename <id> <name>` |
| Remove one; its requests stop | `markhor device revoke <id>` (`--force` removes the last owner, to recover a lockout) |
| Shell in the browser (off by default) | `markhor device terminal <id> on` or `off` |
| Mark the hub that drives chat moves | `markhor device hub <id> on` or `off` |
| Let a device manage devices and make pairing links | `markhor device owner <id> on` or `off` |
| Mint a hub token for the VPS | `markhor device add vps-hub --hub \| ssh <vps> '~/.local/bin/markhor peer add mac http://<mac-ip>:7420'` |

`<id>` is the first column of `device list`. Pair with `--name` so rows are easy to tell apart, and revoke any row
you don't recognise. Settings has the same switches; only owner devices can change them.

> [!WARNING]
> A paired device that can start agents or scripts can run code on this machine. Only pair devices you trust.
> "Owner" guards against mistakes, not against a device that already runs code.

</details>

<details>
<summary><b>Your Mac and a VPS together</b></summary>

Each server keeps its own chats and its own device list, so pair every phone and browser with both: the Mac at
`http://<mac-tailscale-ip>:7420` and the VPS at `https://<vps>.<tailnet>.ts.net`. From the Mac:

```bash
ssh <vps> '~/.local/bin/markhor pair --host <vps>.<tailnet>.ts.net:443 --name my-phone'
```

A link for one server is refused by the other with "That link is for another server". Chats on the Mac stop when it
sleeps or shuts down; chats on the VPS keep running.

In the menu bar app, **Markhor > Switch Server > Add Server…** takes the VPS address or a VPS pairing link and an
optional name, then **Connect**. Later, **Markhor > Switch Server** lists every saved server; pick one and the
windows reload onto it. If the switch fails, the old server stays selected.

Setup guides: [Mac](docs/mac.md), [VPS](docs/vps.md), [VPS operations](docs/vps-operations.md),
[VPS troubleshooting](docs/vps-troubleshooting.md).

</details>

<details>
<summary><b>Where it installs, and how to remove it</b></summary>

| What | Where |
|---|---|
| The `markhor` program | `~/.local/bin/markhor` |
| The menu bar app (macOS) | `/Applications/Markhor.app`, or `~/Applications` if `/Applications` isn't writable |
| The web UI | `~/.local/share/markhor/web` |
| Settings | `~/.config/markhor/markhor.env` |
| Your chats and history | `~/.markhor` |
| Logs | macOS: `~/Library/Logs/markhor/markhor.log`. Linux: `journalctl --user -u markhor` |

On macOS, `curl -fsSL https://markhor.cc/install | sh -s -- --uninstall` stops Markhor and removes the launchd agent
and the menu bar app. On Linux, run `systemctl --user disable --now markhor.service markhor-backup.timer`. Your data
stays; delete `~/.markhor` only if you want your history gone.

</details>

<details>
<summary><b>Troubleshooting</b></summary>

| You see | What to do |
|---|---|
| "no Tailscale address found" | Turn Tailscale on and sign in, or pass `--bind <tailscale-ip>:7420` |
| "That link is for another server" | Pair with a link made by the server you are connecting to |
| An agent works in your shell, but Markhor says the binary isn't found | Fix `PATH=` in `~/.config/markhor/markhor.env`, then install again |
| The other server's projects show offline, or requests fail with a CORS error | Pass `--peer-origin <this page's address>` on that server |
| The Mac's projects show offline | The Mac is asleep, logged out or stopped; history comes back when it wakes |
| "another markhor server already owns the data folder" | Stop the other `markhor serve`, or give it its own `--data-dir` |

More in [docs/mac.md](docs/mac.md#troubleshooting) and [docs/vps-troubleshooting.md](docs/vps-troubleshooting.md).

</details>

## Development

You need Rust, Node 22 and pnpm (`corepack enable pnpm`). Read [ENGINEERING.md](ENGINEERING.md) before changing code.

```bash
cd apps/web && pnpm install && pnpm build && cd ../..
cargo run -p markhor-server -- serve --harness fake --web-dir apps/web/dist
```

Open the `http://127.0.0.1:7420/#token=…` link it prints. The `fake` agent needs no CLI; a message containing
`[fake:hang]` never finishes. Only one server can use a data folder at a time. For the UI alone, run `pnpm dev` in
`apps/web` and open it with `?mock=1` for demo data.

To install your own build on the Mac (this restarts Markhor, so running turns end):

```bash
cargo build --release -p markhor-server && (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
deploy/macos/install.sh
```

<details>
<summary><b>Checks</b></summary>

```bash
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

```bash
cd apps/web && pnpm typecheck && pnpm lint && pnpm format && pnpm test && pnpm tokens:check && pnpm build
```

The web `pnpm test` also runs the desktop JavaScript security tests in `apps/desktop/src-tauri/src/**/*.test.mjs`.

```bash
cd apps/desktop/src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Performance gates need the release build and `apps/web/dist`:

```bash
cargo build --release -p markhor-server --bin markhor --example seed-history && cd tools/bench && pnpm install && pnpm bench --quick
```

Reports land in `docs/perf/`. Every scenario runs on Chromium and on Playwright's WebKit against the same server, and
both are gated (`--engine chromium` for one engine; run `pnpm exec playwright install webkit` once).
`--group <phase|import|composer|input|layout>` runs one group; `input` (S9, S10) and `layout` (S17) are not in the
default run, and `input` is Chromium only. `pnpm bench:wkwebview` is the manual run in a real WKWebView window.

</details>

<details>
<summary><b>Project layout</b></summary>

| Path | What |
|---|---|
| `crates/contract` | Shared types and golden JSON fixtures |
| `crates/server` | The `markhor` binary: SQLite journal, queue, dispatcher, HTTP and SSE |
| `crates/adapter-claude` | Claude Code via `claude -p` stream-json |
| `crates/adapter-codex` | Codex via `codex app-server` JSON-RPC |
| `crates/adapter-opencode` | OpenCode via one headless `opencode serve` (v2 HTTP and SSE) |
| `crates/adapter-pi` | pi via `pi --mode rpc` JSONL (see its `PROTOCOL.md`) |
| `crates/adapter-cursor` | Cursor via `cursor-agent -p --output-format stream-json`, one process per turn |
| `crates/adapter-acp` | Any Agent Client Protocol agent over stdio, one process per turn |
| `crates/adapter-fake` | Scriptable fake agent for tests and demos |
| `crates/mobile-core` | Rust core shared by the iOS and Android apps |
| `apps/web` | React UI, desktop and phone layouts |
| `apps/desktop` | Mac menu bar app (Tauri) around the same web UI; its own cargo workspace, see [docs/mac.md](docs/mac.md#desktop-app) |
| `apps/ios`, `apps/android` | Native shells, built from source only: [apps/ios/README.md](apps/ios/README.md), [docs/android.md](docs/android.md) |
| `deploy/macos`, `deploy/linux` | Installers: launchd agent on macOS, systemd user service on Linux |

The contract specs are [wave 1](docs/superpowers/specs/2026-10-24-markhor-contract-design.md),
[runtime](docs/superpowers/specs/2026-10-24-markhor-runtime-design.md) and
[v2](docs/superpowers/specs/2026-10-24-markhor-contract-v2-design.md). The model and its rules are in
[DOMAIN.md](DOMAIN.md), and the words in [GLOSSARY.md](GLOSSARY.md).

</details>

## Release

1. Once, on a Mac: `brew install zig cargo-zigbuild`.
2. Optionally tag the commit `vX.Y.Z`. The release is named after `git describe`, so an untagged build gets a name
   like `v0.1.0-724-g8ed72c6a`.
3. Put the signing settings in `~/.config/markhor/release.env` (`MARKHOR_UPDATE_KEY`, `MARKHOR_UPDATE_SIGNING_KEY`
   as a path to the private key, `MARKHOR_DESKTOP_UPDATE_URL`, `MARKHOR_DESKTOP_UPDATE_KEY`).
4. From a clean checkout, run `source ~/.config/markhor/release.env && scripts/release/release.sh --publish`.

It builds a universal macOS server and menu bar app (ad-hoc signed) and static Linux servers for x86_64 and arm64,
packs each with the web UI and its installer, and publishes them to
[markhor-releases](https://github.com/zainzafar90/markhor-releases). The name is baked into the server, so installs
from a release offer the next one as an update; builds from source never do. Without `--publish` it only builds, into
`target/release-packages`. `crates/server` and the desktop app's `tauri.conf.json` and `Cargo.toml` also carry a
version (`0.1.0`), which the release name does not read. Details in [docs/mac.md](docs/mac.md#7-publish-a-release).
