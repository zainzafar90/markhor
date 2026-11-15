# Run Markhor on your Mac

The Mac runs its own Markhor next to the VPS. It is installed as a launchd user agent, bound to the Mac's
Tailscale address, the same way the VPS installer works. Each browser pairs with each environment once and
shows both sets of projects in one sidebar. When the Mac sleeps, its projects show as offline; their history
stays on the Mac and comes back when it wakes. VPS setup is in [vps.md](vps.md).

## 1. Before you start

- The Tailscale app, signed in to the same tailnet as the VPS and your phone. The installer finds its CLI on
  `PATH` or inside `/Applications/Tailscale.app`.
- Rust, Node 22 and pnpm (`corepack enable pnpm`), plus the agent CLIs you want (`claude`, `codex`,
  `opencode` v2), each logged in.
- Markhor runs only while you are logged in to the Mac. After a restart it starts again when you log in.

## 2. Build and install

From the repo root:

```bash
cargo build --release -p markhor-server && (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
```

Preview what the installer will do. Nothing is written:

```bash
deploy/macos/install.sh --harness claude --harness codex --dry-run
```

Then install for real, from a shell where every agent CLI is on `PATH` (the installer records your `PATH`
for the agent):

```bash
deploy/macos/install.sh --harness claude --harness codex --harness opencode
```

It binds to `<mac-tailscale-ip>:7420` (`tailscale ip -4`). If no Tailscale address is found it stops; pass
`--bind <tailscale-ip>:7420` yourself. It then prints `http://<mac-tailscale-ip>:7420/#token=…`.

| What | Where |
|---|---|
| Binary | `~/.local/bin/markhor` |
| Web files | `~/.local/share/markhor/web` |
| Settings | `~/.config/markhor/markhor.env` (mode 600) |
| Data and token | `<data>`: `~/.markhor` by default; `MARKHOR_DATA_DIR` in `markhor.env` names it |
| launchd agent | `~/Library/LaunchAgents/local.markhor.plist` |
| Log | `~/Library/Logs/markhor/markhor.log` (the token is never written there) |

**Upgrade later:** `git pull`, rebuild, rerun the installer. Your settings file is kept. A flag you pass
again (`--bind`, `--harness`, `--peer-origin`, `--tailscale-https`) replaces its line; the rest stays.

## 3. Pair, and let each environment allow the other

Open each environment's link once in every browser you use (Mac and phone). The browser remembers both.

**Phone:** an iPhone home-screen app keeps its own storage, so pairing in Safari does not carry over. Open the app
and paste the link into its "Pairing link or token" box. A link tapped inside another app's in-app browser pairs
that browser, not Safari; open it in Safari (or paste it into the home-screen app) instead. Each link works once.

The web app you open comes from one server and calls the other, so each server must allow the other's web
address. That address is the link without the `/#token=…` part: `http://100.x.y.z:7420` or
`https://<host>.<tailnet>.ts.net`. On the Mac, allow the VPS:

```bash
deploy/macos/install.sh --peer-origin https://markhor.<tailnet>.ts.net
```

On the VPS (`ssh zain@markhor`, `cd ~/markhor`), allow the Mac:

```bash
deploy/linux/install.sh --peer-origin https://<mac-host>.<tailnet>.ts.net
```

`--peer-origin` is repeatable. It must be exactly `http(s)://host[:port]`: lowercase, no path, no `*`, and
no `:443` or `:80` (browsers leave the default port out). It only lets that page's requests through; every
request still needs that server's token.

## 4. Use the same scheme on both

If the VPS uses Tailscale HTTPS, the Mac must too, and the other way round. A page served over `https://`
may not call an `http://` server; browsers block it as mixed content.

For HTTPS: turn on **MagicDNS** and **HTTPS Certificates** in the Tailscale admin console (DNS page), then:

```bash
deploy/macos/install.sh --tailscale-https --peer-origin https://markhor.<tailnet>.ts.net
```

A new install binds `127.0.0.1:7420`; on an existing install add `--bind 127.0.0.1:7420`, which `--tailscale-https` does not set. Tailscale serves it at `https://<mac-host>.<tailnet>.ts.net/`, and the
installer prints that link with the token.

Browser notifications also need an HTTPS address, so on plain HTTP the app says "Notifications need a secure
HTTPS address." Rerun the installer with `--tailscale-https` to get one. The desktop app does not need this: it
posts its own system notices.

## 5. Day to day

| Task | Command |
|---|---|
| Status | `launchctl print gui/$(id -u)/local.markhor` |
| Log | `tail -f ~/Library/Logs/markhor/markhor.log` |
| Restart | `launchctl kickstart -k gui/$(id -u)/local.markhor` (running turns end as "outcome unknown") |
| Pair a new device | `~/.local/bin/markhor pair --data-dir <data> --host <bind from markhor.env>` (link works once, 10 min) |
| Devices | `~/.local/bin/markhor device list --data-dir <data>` · `... device rename <id> <name>` · `... device revoke <id>` |
| Terminal for a device (off by default) | `~/.local/bin/markhor device terminal <id> on --data-dir <data>` · `... off`; the host token always may; refused under `--allow-public-bind` |
| Hub for a device (off by default) | `~/.local/bin/markhor device hub <id> on --data-dir <data>` · `... off`; only the hub (the VPS) may lock, unlock or finish a chat move here, so mark the `vps-hub` device once. New hub pairings use `device add vps-hub --hub` |
| Backup now | `~/.local/bin/markhor backup --data-dir <data> --to ~/markhor-now.db` |

The installer also adds a launchd job (`local.markhor.backup`) that backs up to `<data>/backups` at 03:00 daily
(run at wake if the Mac was asleep) and deletes copies older than 14 days. Errors go to
`~/Library/Logs/markhor/backup.log`.

## 6. Uninstall

```bash
deploy/macos/install.sh --uninstall
```

This stops the agent and removes its plist. It never deletes `<data>` or your settings. If you used
`--tailscale-https`, also run `tailscale serve reset`. To remove everything, delete `~/.local/bin/markhor`,
`~/.local/share/markhor`, `~/.config/markhor` and, only if you want your history gone, `<data>`.

## 7. Publish a release

Other people install with `curl -fsSL https://markhor.cc/install | sh`, on a Mac or a Linux server. That script picks
the package for their OS and CPU from the public [markhor-releases](https://github.com/zainzafar90/markhor-releases)
repo, checks its SHA-256 and runs this installer (or `deploy/linux/install.sh`) from the unpacked files. To publish,
on a Mac with `brew install zig cargo-zigbuild`, from a clean checkout:

```bash
scripts/release/release.sh --publish
```

It builds a universal macOS server and menu bar app (both ad-hoc signed) and static Linux servers for x86_64 and
arm64, packs each with the web UI and its installer, and names the release after `git describe` (tag a commit
`vX.Y.Z` first for a clean name). Without `--publish` it only builds, into `target/release-packages`. Downloads made
with `curl` carry no quarantine flag, so Gatekeeper does not block the unsigned binary or app; a Developer ID is
only needed for a DMG or the App Store.

The script also bakes that name into the server (`MARKHOR_RELEASE_TAG`), so installs from a release can update
themselves. Once a day the server reads the latest release; when it is newer, the web UI shows "Markhor vX is out"
with What's new, the install command and, on owner devices, Update. Update refuses while a chat is running. It
downloads this OS's checksum file, checks its signature against the key baked into the build, then downloads the
package, checks its SHA-256 and runs the packaged installer with no flags, so settings, data and pairings stay; the
server restarts and open pages reload. The installer's errors go to `~/.markhor/update/install.log`. Builds from
source never offer an update, and a build with no signing key shows new releases but never installs them. To test
against a local fake release, set `MARKHOR_RELEASES_URL=http://127.0.0.1:<port>` (loopback only) in `markhor.env`, then rerun `deploy/macos/install.sh` (the launchd agent keeps its own copy of the settings; a restart alone does not read the file);
it serves `/releases/latest` and `/releases/latest/download/<file>`, including the `.sha256.sig` files.

### Signed updates

Only you hold the private key. Make it once, somewhere outside the repo (a password manager or an encrypted disk):

```bash
deploy/release/update-key-create.sh ~/keys/markhor-update.pem
```

It writes the private key with mode 600 and prints only the public key, one line of base64. The public key is not
secret. Set both when you build a release:

```bash
export MARKHOR_UPDATE_KEY='<the public key line>'
export MARKHOR_UPDATE_SIGNING_KEY=~/keys/markhor-update.pem
scripts/release/release.sh --publish
```

The public key is baked into the server, so nothing at run time can swap it. The script checks that the private key
matches it, signs each `markhor-*.tar.gz.sha256` into a `.sha256.sig` next to it, and uploads the signatures with
the packages. To sign by hand: `deploy/release/update-sign.sh <private key> <file>.sha256...`. Releases are read from
markhor-releases on GitHub; to serve them from your own site instead, also set `MARKHOR_UPDATE_URL=https://...`
(https only) to a folder laid out like the fake release above.

The desktop app updates the same way but has its own two build-time values: `MARKHOR_DESKTOP_UPDATE_URL` (https
address of the update manifest) and `MARKHOR_DESKTOP_UPDATE_KEY` (the minisign public key Tauri checks). Both are
baked in and no setting can change them; with neither set, or only one, the desktop updater stays off.

Keep the same key. A server only installs releases signed by the key it was built with, so after a new key, or if
the key is lost, every install needs the install command once more.

## Desktop app

`apps/desktop` is a small menu bar app around the same web UI (no second UI). It does not run agents or a second
copy of the transcript; it opens a window on a Markhor server.

```bash
cd apps/desktop && pnpm install && pnpm tauri build --bundles app   # src-tauri/target/release/bundle/macos/Markhor.app
codesign --force --deep --sign - --entitlements src-tauri/Entitlements.plist <path to Markhor.app>
```

To install a local build, quit Markhor, replace `/Applications/Markhor.app` with the signed copy and open it. The
signing step is the same ad hoc one `scripts/release/release.sh` runs.

The release installer (`curl -fsSL https://markhor.cc/install | sh`) puts it in `/Applications` (or `~/Applications`). It is ad-hoc signed
only: installed that way it opens without a prompt, but a copy downloaded in a browser makes macOS ask first.
Notarising needs Zain's Apple Developer ID.

- **Which server:** the last one used, then the launchd agent's `--bind` (read from `local.markhor.plist`), then the
  saved list. The first that answers as Markhor wins. If none does, a local page lists what was tried, retries with
  backoff while it is open, and lets you paste a server address or pairing link.
- **Never stops what it didn't start.** Quit, crash or ⌘W never touch the launchd agent, the VPS or a running turn.
  "Start Markhor here" (off unless `local_server.allowed`) starts a detached server that keeps running after quit;
  only that one is restarted if it crashes. It is not offered while the launchd agent is installed.
- **Menu bar item:** ring = connected, ring with dot and a count = chats need you, crossed = offline. ⌘W closes the
  window and frees its memory; the menu bar item stays. ⌘Q asks first while runs are active (they keep running).
- **Shortcuts:** the web app's own ⌘K, ⌘N, ⌘, ⌘1–9 work unchanged. New window is ⇧⌘N. Zoom ⌘= ⌘- ⌘0.
- **Links:** `markhor://chat/<id>` opens that chat. Other links open in your browser.
- **Settings:** ⌘, opens Settings in the web UI. Markhor > Desktop Settings File… opens `~/Library/Application Support/local.markhor.desktop/desktop-settings.json`.
  Keys: `servers` (`name`, `url`), `use_launchd_agent`, `local_server` (`allowed`, `binary`, `web_dir`, `bind`,
  `data_dir`, `harnesses`) and `global_shortcut` (for example `"Alt+Shift+Z"`; off when null). An old
  `keychain_tokens` key is ignored. Changes apply on the next search (Retry) or launch.
- **Tokens:** the server's token lives in the macOS Keychain (service `local.markhor.desktop`, account = server
  origin) and in page memory, never in WebView storage. On first run a token still in WebView storage is written to
  the Keychain, read back and compared, and only then cleared; any failure keeps the old copy and logs why. A
  rejected token removes the Keychain item. Paired extra servers move their tokens the same way.
- **Logs:** `~/Library/Logs/local.markhor.desktop/desktop.log`; a server the app started logs to
  `~/Library/Logs/markhor/desktop-server.log`. Tokens are never logged.
- **Performance (S18, measured 2026-10-25):** app 5.9 MiB, launch to first row 455 ms, hidden idle 37 MiB, idle CPU
  0.00%, menu bar update about 200 ms, wake to live stream about 1 s. `cd tools/bench && pnpm bench:desktop`
  re-measures it (needs the release app, `target/release/markhor`, `seed-history` and `apps/web/dist`).

## Window and navigation

- **Title bar:** the window has no title bar strip. The page runs under it and the traffic lights sit in the
  sidebar's top row, with Back, Forward and Toggle Sidebar to their right. With the sidebar hidden, the pane header
  holds the lights and the same three buttons. Only the Mac app does this; browsers and phones are unchanged.
- **Dragging:** the pane header, the sidebar top row and the connect page drag the window; double click zooms it.
  Tauri's own `data-tauri-drag-region="deep"` handler does this, so the server's page and the connect page get only
  `core:window:allow-start-dragging` and `core:window:allow-internal-toggle-maximize`.
- **Keys:** ⌘[ Back, ⌘] Forward, ⌃⌘S Toggle Sidebar (all rebindable in Settings > Shortcuts). The Go menu (Back,
  Forward, New Chat) and View > Toggle Sidebar carry no accelerator, so the web app owns every key and nothing
  fires twice; the items reach the page as a `markhor:command` event. ⌘N, ⌘K and ⌘, stay with the web app.
- **Not done:** the two-finger swipe back. wry has `with_back_forward_navigation_gestures`, but Tauri 2.12 does not
  expose it on the window builder.
- **Full screen:** the space left for the traffic lights stays when they hide.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| "no Tailscale address found" | Tailscale is off, signed out, or its CLI isn't found | Turn Tailscale on, or pass `--bind <tailscale-ip>:7420` (from the Tailscale menu bar icon) |
| "missing target/release/markhor" or "missing apps/web/dist" | Not built, or not run from the repo root | Run the build in step 2 from the repo root |
| "Markhor did not start" | The server refused to start | Read `~/Library/Logs/markhor/markhor.log`; the last lines name the cause |
| The log says "…the access token would travel unencrypted" | `MARKHOR_BIND` is not a private or Tailscale address | Fix `MARKHOR_BIND` in `markhor.env`, then rerun the installer |
| The log says "another markhor server already owns the data folder" | A `markhor serve` from a terminal uses `<data>` | Stop it, or give it its own `--data-dir` |
| The log says "--peer-origin … must be http(s)://host[:port]" | The origin has a path, a wildcard, capitals or a default port | Fix `MARKHOR_PEER_ARGS` in `markhor.env` (or pass it again), then rerun |
| Markhor doesn't come back after waking or logging in | Tailscale wasn't up yet | Nothing to do: launchd retries every few seconds until the address exists |
| "launchctl bootstrap failed" | The old agent was still shutting down | Rerun the installer, or run the printed `launchctl bootstrap` command |
| An agent works in your shell but Markhor says the binary isn't found | The agent's `PATH` doesn't include it | Fix `PATH=` in `markhor.env`, then rerun the installer |
| The other environment's projects show offline, or requests fail with a CORS error | That server doesn't allow this page's address | Add `--peer-origin <this page's address>` on that server (step 3) |
| Requests from an `https://` page to the Mac fail with "mixed content" | One environment uses HTTPS and the other doesn't | Use the same scheme on both (step 4) |
| `--tailscale-https` says "tailscale serve failed" | Tailscale is signed out, or HTTPS is off for the tailnet | Sign in, turn on HTTPS Certificates, then rerun |
| `--tailscale-https` says "no MagicDNS name" | MagicDNS is off | Turn on MagicDNS in the Tailscale admin console (DNS page), then rerun |
| The Mac's projects show offline | The Mac is asleep, logged out, or Markhor stopped | Wake it or log in; history comes back as it was. Check status with the command in step 5 |
