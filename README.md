# Markhor

A fast, reliable chat UI for native coding agents (Claude Code, Codex and OpenCode).
It runs on your Mac or headless on a VPS, and you reach it from desktop and phone browsers.
Sends are never lost, duplicated or silently re-sent, even over a bad network.

- Code rules: [ENGINEERING.md](ENGINEERING.md)
- Contract: [wave 1](docs/superpowers/specs/2026-10-24-markhor-contract-design.md),
  [runtime](docs/superpowers/specs/2026-10-24-markhor-runtime-design.md),
  [v2](docs/superpowers/specs/2026-10-24-markhor-contract-v2-design.md)
- Old plan (background only): [agent-workspace-plan/](agent-workspace-plan/START_HERE.md)
- Run it on a VPS: [setup](docs/vps.md), [operations](docs/vps-operations.md), [troubleshooting](docs/vps-troubleshooting.md)
- Run it on your Mac, next to the VPS: [setup, pairing and troubleshooting](docs/mac.md)
- Lessons from the first attempt: [docs/legacy-learnings.md](docs/legacy-learnings.md)

## Layout

| Path | What |
|---|---|
| `crates/contract` | Shared types and golden JSON fixtures |
| `crates/server` | `markhor` binary: SQLite journal, queue, dispatcher, HTTP + SSE |
| `crates/adapter-claude` | Claude Code via `claude -p` stream-json |
| `crates/adapter-codex` | Codex via `codex app-server` JSON-RPC |
| `crates/adapter-opencode` | OpenCode via one headless `opencode serve` (v2 HTTP + SSE) |
| `crates/adapter-pi` | pi via `pi --mode rpc` JSONL (see its `PROTOCOL.md`) |
| `crates/adapter-cursor` | Cursor via `cursor-agent -p --output-format stream-json`, one process per turn (see its `PROTOCOL.md`) |
| `crates/adapter-acp` | Any agent that speaks the Agent Client Protocol (ACP) over stdio, one process per turn |
| `crates/adapter-fake` | Scriptable fake agent for tests and demos |
| `apps/web` | React UI (desktop + phone layout) |
| `apps/desktop` | Mac menu bar app (Tauri) around the same web UI; own cargo workspace, see [docs/mac.md](docs/mac.md#desktop-app) |

## Run

```bash
cd apps/web && pnpm install && pnpm build && cd ../..
```

```bash
cargo run -p markhor-server -- serve --harness claude --harness codex --web-dir apps/web/dist
```

Open the `http://127.0.0.1:7420/#token=…` link it prints. `--harness` is repeatable; the first is
the default, and each chat picks one. Use `--harness fake` to try it without an agent; a message
containing `[fake:hang]` never finishes. Only one server can use a data folder at a time.

ACP agents (Hermes, Gemini CLI and others) are configured with `markhor acp add <id>`: a known id such as `hermes`
prints a suggested command and needs `--yes`, any other agent takes `--command <binary> --arg <x>`. Restart the
server to use it; the agent then appears in the new-chat picker. See [wave 6 ACP spec](docs/specs/2026-10-26-wave-6-acp-agents.md).

## Update the Mac install

The installer copies an existing build; it does not build. Build first, then install:

```bash
cargo build --release -p markhor-server && (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
deploy/macos/install.sh
```

The install restarts Markhor, so running turns end. Check it took: `~/.local/bin/markhor device --help` lists `rename`.

## Devices

Every paired phone, browser or hub is a device. Commands use `~/.markhor`, the same
folder the service uses; pass `--data-dir` only for a different one (on the Mac, the binary is `~/.local/bin/markhor`).

| Task | Command |
|---|---|
| Pair a new device (link works once, 10 min) | `markhor pair --host <host:port> --name <name>` |
| List devices (tokens never shown) | `markhor device list` |
| Rename one | `markhor device rename <id> <name>` |
| Remove one; its requests stop (refuses the last owner; `--force` removes it anyway, to recover a lockout) | `markhor device revoke <id>` · `--force` |
| Shell in the browser (off by default) | `markhor device terminal <id> on` · `off` |
| Mark the hub that drives chat moves | `markhor device hub <id> on` · `off` |
| Let a device change devices and make pairing links (devices paired by `markhor pair` already are owners; the last owner cannot be turned off) | `markhor device owner <id> on` · `off` |
| Mint a hub token for the VPS | `markhor device add vps-hub --hub \| ssh zain@markhor '~/.local/bin/markhor peer add mac http://<mac-ip>:7420'` |

The same list, rename, revoke, shell and hub switches, and one-use pairing links (with a QR code) are in Settings, under Devices paired to this server. Only owner devices can change anything there; other devices see the list read-only. `<id>` is the first column of `device list`. Pair with `--name` so rows are easy to tell apart; a row you don't
recognise should be revoked.

Trust boundary: a paired device that can start agents or scripts can run code on this machine, so only pair devices you trust. "Owner" guards device management against mistakes and casual misuse, not against a device that already runs code. Changing project scripts is owner-only.

### Mac and VPS are separate servers

Each server has its own chats and its own device list. A device sees a server's chats only after it pairs with
that server, so pair each phone or browser with both (the Mac at `http://100.88.140.26:7420`, the VPS at
`https://markhor.tailde7922.ts.net`). From the Mac:

```bash
ssh zain@markhor '~/.local/bin/markhor pair --host markhor.tailde7922.ts.net:443 --name iphone-zain'
```

Paste the printed link into the "Pairing link or token" box. On an iPhone, paste it inside the home-screen app;
pairing in Safari does not carry over. A link for one server is refused by the other ("That link is for another
server"), in browsers, on the iPhone and in the desktop app; the desktop app adds a hint to use Switch Server.

Chats on the Mac stop when the laptop sleeps or shuts down; chats on the VPS keep running.

### Point the desktop app at the VPS

The desktop app opens the last server it used, then the Mac. Switch from its menu, no quit and no file editing:

1. **Markhor > Switch Server > Add Server…**, paste the VPS address (`https://markhor.tailde7922.ts.net`) or a VPS
   pairing link (`--name macos-app`) and an optional name (`VPS`), then Connect. A server the app does not know yet
   asks you to confirm, showing its full address with `http://` or `https://`, and is then saved to the menu.
2. With an address only, the app shows the pairing box for that server; paste a pairing link there.

Later, **Markhor > Switch Server** lists every saved server (name and full address) with a check on the current one;
pick one and the windows reload onto it. If the switch fails, the old server stays selected.

Only this local "Add a server" page (served by the app, not by any server) can pair another server. A server's own
page cannot switch servers, so a pairing link never passes through a server's JavaScript. With several windows open,
the pairing link goes to one window; the others reload once it has its token.

## Check

```bash
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

```bash
cd apps/web && pnpm typecheck && pnpm lint && pnpm format && pnpm test && pnpm tokens:check && pnpm build
```

The web `pnpm test` command also runs the desktop JavaScript security tests in
`apps/desktop/src-tauri/src/**/*.test.mjs`.

```bash
cd apps/desktop/src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Performance gates (needs the release build and `apps/web/dist`): `cargo build --release -p markhor-server --bin markhor --example seed-history && cd tools/bench && pnpm install && pnpm bench --quick`; reports land in `docs/perf/`. It runs every scenario on Chromium and on Playwright's WebKit against the same server and gates both (`--engine chromium` for one engine; needs `pnpm exec playwright install webkit` once). `--group <phase|import|composer|input|layout>` runs one group; `input` (S9, S10) and `layout` (S17 alone) are not in the default run, and `input` is Chromium only. `pnpm bench:wkwebview` is the manual, non-blocking run in a real WKWebView window.
