# Switching from Zenro to Markhor

The code, binary and installers now say Markhor. Nothing on your machines changes until you do the steps below.
The installers never stop, unload or overwrite an existing `local.zenro` job or `zenro.service`; they refuse to run
while any old unit is enabled or running (server, backup service, backup timer; on the Mac, a loaded job or a
`local.zenro.plist` still in `LaunchAgents`), so disable and stop them first.

## What still reads the old names

| Old | Behaviour now |
|---|---|
| `~/.zenro` | Used whenever it exists, else `~/.markhor`. `--data-dir` always wins; `MARKHOR_DATA_DIR` is an explicit override. |
| `ZENRO_*` environment variables | Read after the `MARKHOR_*` name (adapter binary overrides, desktop probes). |
| `~/.config/zenro/zenro.env` | Seeds `~/.config/markhor/markhor.env` on a new install (`ZENRO_` lines become `MARKHOR_`). The old file is not touched. |
| `zenro://` links | Still open chats and pair links on iOS, Android and the desktop. New links use `markhor://`. |
| `zenro-worktrees=1`, `zenro-summary=1`, `X-Zenro-Worktrees` | Accepted by the server. New web and phone clients send both spellings. |
| `/__zenro/enter`, `__zenro` cookies | The server returns `/__zenro/enter`, accepts both paths and mints only `__zenro_pv_*` cookies; both prefixes are stripped and reserved toward dev servers. |
| Device tokens | New tokens still start `zenro_` (an old server or peer accepts them); `markhor_` tokens are accepted too. |
| Push click message | The worker sends `zenro.open-chat`; pages accept `markhor.open-chat` too. |
| `local.zenro.plist` | The desktop app finds it when `local.markhor.plist` is absent. |
| Saved desktop `local_server` paths | An old default binary or web folder is swapped for the new one only when the new one exists; otherwise the working old path stays. Custom paths stay. |
| Backups | `zenro-*.db` and `markhor-*.db` are both pruned and uploaded (newest by timestamp). |

## Never renamed

Ids and stored data keep their old spelling so old and new builds agree: hash domains (`zenro-send-again`,
`zenro-retry-failed`, `zenro-steer-run`, `zenro-steer-command`, `zenro.cmd.v1` and every other `zenro.*.vN`),
the Claude MCP server name `zenro` (tools are `mcp__zenro__*`), the bundle id and `applicationId` `local.zenro.mobile`, the Keychain service, the Tauri id `local.zenro.desktop`,
every browser storage key (`localStorage` `zenro.*`, `<origin>|zenro.*` peer keys, IndexedDB names), the `zenro.token` key the desktop page bridge watches, the iOS `zenro.theme`, `zenro.roundness` and `zenro.haptics` defaults, the `__zenro` preview cookie names and the `zenro.open-chat` push message (never shown to anyone; renaming only risks data), the data folder `~/.zenro` (the database stores absolute paths under it for scratch chats and managed accounts, so it never moves), the data-folder files (`zenro.sqlite3`, `zenro.lock`, `zenro.backup`), the `zenro/` branch prefix, `refs/zenro/`,
`.zenro-worktrees`, `.zenro-save-*`, `.zenro-restore-*`, the offsite backup key prefix and the push notice tags.

## The data folder

It never moves. A box that has `~/.zenro` keeps it forever; a fresh box gets `~/.markhor`. Every default (server,
installers, backup and offsite scripts) picks `~/.zenro` if it exists, else `~/.markhor`, so the commands and the
service agree without a pin. The installers write the choice to `MARKHOR_DATA_DIR` in `~/.config/markhor/markhor.env`
(an explicit override; kept on reruns) and refuse when both folders exist and nothing is pinned, or the pin names a
missing folder. Never create an empty `~/.markhor` next to a `~/.zenro` you use. `<data>` below is the chosen folder;
run `markhor` commands with `--data-dir <data>`.

Every step below can be repeated after an interruption. If a step fails, stop and re-enable the old units (shown per step).

Back up the database first (on the VPS: `systemctl --user start zenro-backup.service`, then copy the newest
`<data>/backups/zenro-*.db` outside `backups/`, since pruning removes old ones). Markhor's first start upgrades the
schema (44 to 48), and the old Zenro binary cannot open it after that: going back past that point means stopping
Markhor and restoring that copy as `<data>/zenro.sqlite3`.

## Steps (Mac)

1. Stop and disable the old server: `launchctl bootout gui/$(id -u)/local.zenro`; check
   `launchctl print gui/$(id -u)/local.zenro` now fails; only then `mv ~/Library/LaunchAgents/local.zenro.plist ~/Library/LaunchAgents/local.zenro.plist.off`.
   Rerun-safe: skip what is already done.
2. Stop any Markhor left from an earlier attempt: `launchctl bootout gui/$(id -u)/local.markhor` (ignore "not found").
3. Build `target/release/markhor` and `apps/web/dist`, then run `deploy/macos/install.sh` (flags as before). It installs
   `~/.local/bin/markhor`, writes `local.markhor.plist` (settings from `markhor.env`, agent binary overrides included) and starts it.
   If it fails, go back (the "Back to Zenro" block below).
4. Verify: `curl -s -o /dev/null -w '%{http_code}' http://<bind from markhor.env>/` prints 200, and
   `lsof -p $(launchctl print gui/$(id -u)/local.markhor | awk '/pid =/{print $3}') | grep zenro.sqlite3` names `<data>`.
   If not, go back (the "Back to Zenro" block below).
5. Only then remove the old pieces: `rm ~/Library/LaunchAgents/local.zenro.plist.off ~/.local/bin/zenro`.

**Back to Zenro** (after a failed step 3 or 4; Markhor must be fully gone first, both share `~/.zenro`):

1. `launchctl bootout gui/$(id -u)/local.markhor` (ignore "not found"), check `launchctl print gui/$(id -u)/local.markhor` fails.
2. `mv ~/Library/LaunchAgents/local.markhor.plist ~/Library/LaunchAgents/local.markhor.plist.off` so it cannot load at login.
3. `mv ~/Library/LaunchAgents/local.zenro.plist.off ~/Library/LaunchAgents/local.zenro.plist`, then
   `launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/local.zenro.plist`.
4. Check the old process owns the store: `lsof -p $(launchctl print gui/$(id -u)/local.zenro | awk '/pid =/{print $3}') | grep zenro.sqlite3`.

## Steps (VPS)

1. `systemctl --user disable --now zenro.service zenro-backup.timer`, then wait until
   `systemctl --user is-active zenro.service zenro-backup.service` prints `inactive` for both (a running backup finishes first).
2. `systemctl --user disable --now markhor.service markhor-backup.timer` (ignore "not found"), and wait until
   `systemctl --user is-active markhor-backup.service` prints `inactive`.
3. Pull, build, run `deploy/linux/install.sh` (same flags). It installs `markhor.service`, `markhor-backup.timer`,
   `~/.local/bin/markhor`, and succeeds only when the service is active and answers on its bind.
   If it fails: `systemctl --user disable --now markhor.service markhor-backup.timer`, then
   `systemctl --user enable --now zenro.service zenro-backup.timer`.
4. Verify: `curl -s -o /dev/null -w '%{http_code}' http://<bind from markhor.env>/` prints 200;
   `ls -l /proc/$(systemctl --user show -p MainPID --value markhor)/fd | grep zenro.sqlite3` names `<data>`;
   check `journalctl --user -u markhor -n 50`. If not, undo as in step 3.
5. Only then remove the old units from `~/.config/systemd/user` and run `systemctl --user daemon-reload`.

## Phones and desktop

Pairings survive (the bundle ids, Keychain service and ids are unchanged). Reinstall from `apps/ios/Markhor.xcodeproj`
and `apps/android` when convenient. Old paired phones keep working against the new server, and new builds work against
an old server.

## Optional

Rename the GitHub repository (GitHub redirects the old URL), the VPS checkout folder and the Tailscale host name.
The docs still use the current host names (`zenro` SSH alias, tailnet name, `~/zenro` checkout).
