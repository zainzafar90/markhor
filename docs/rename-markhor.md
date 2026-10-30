# Switching from Zenro to Markhor

The code, binary and installers now say Markhor. Nothing on your machines changes until you do the steps below.
The installers never stop, unload or overwrite an existing `local.zenro` job or `zenro.service`; they refuse to run
while it is loaded, so stop it first.

## What still reads the old names

| Old | Behaviour now |
|---|---|
| `~/.zenro` | Used in place when `~/.markhor` does not exist (logged once). `--data-dir` always wins. |
| `ZENRO_*` environment variables | Read after the `MARKHOR_*` name (adapter binary overrides, desktop probes). |
| `~/.config/zenro/zenro.env` | Seeds `~/.config/markhor/markhor.env` on a new install (`ZENRO_` lines become `MARKHOR_`). The old file is not touched. |
| `zenro://` links | Still open chats and pair links on iOS, Android and the desktop. New links use `markhor://`. |
| Browser `markhor.*` keys | None are written now. If a renamed build ran once, a one-shot repair copies each `markhor.*` key back to `zenro.*` when that is missing, then removes it; on a conflict both stay and the `zenro.*` value wins. |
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
every browser storage key (`localStorage` `zenro.*`, `<origin>|zenro.*` peer keys, IndexedDB names), the `zenro.token` key the desktop page bridge watches, the iOS `zenro.theme`, `zenro.roundness` and `zenro.haptics` defaults, the `__zenro` preview cookie names and the `zenro.open-chat` push message (never shown to anyone; renaming only risks data), the data-folder files (`zenro.sqlite3`, `zenro.lock`, `zenro.backup`), the `zenro/` branch prefix, `refs/zenro/`,
`.zenro-worktrees`, `.zenro-save-*`, `.zenro-restore-*`, the offsite backup key prefix and the push notice tags.

## Choose the data folder first

The installers pick the data folder once and write it into the service (`--data-dir`; `MARKHOR_DATA_DIR` in
`~/.config/markhor/markhor.env`, shared by the service and the backup job, kept on reruns): the pin if there is one,
else `~/.markhor` if it exists, else `~/.zenro`. They refuse when both folders exist and nothing is pinned, and when
the pin names a folder that does not exist. Decide before installing:

- **Keep `~/.zenro`** (simplest): change nothing.
- **Rename it**: move it while every old unit is stopped and **before** installing, then fix any pin (below).

Never move the folder while a server or backup is running, and never create an empty `~/.markhor` next to a
`~/.zenro` you still use. `<data>` below means the chosen folder; run `markhor` commands with `--data-dir <data>`.

## Steps (Mac)

1. Stop the old server: `launchctl bootout gui/$(id -u)/local.zenro`; check `launchctl print gui/$(id -u)/local.zenro` fails.
2. Only to rename the folder: `[ ! -e ~/.markhor ] || echo STOP`; if it prints STOP, stop here. Otherwise `mv ~/.zenro ~/.markhor`.
3. Build `target/release/markhor` and `apps/web/dist`, then run `deploy/macos/install.sh` (flags as before). It installs
   `~/.local/bin/markhor`, writes `local.markhor.plist` with the chosen folder (pinned in `markhor.env`) and starts it.
4. Verify the store: `~/.local/bin/markhor device list --data-dir <data>` shows your devices, and
   `lsof -p $(launchctl print gui/$(id -u)/local.markhor | awk '/pid =/{print $3}') | grep zenro.sqlite3` names `<data>`.
5. Only then remove the old pieces: `rm ~/Library/LaunchAgents/local.zenro.plist ~/.local/bin/zenro`.

## Steps (VPS)

1. `systemctl --user stop zenro.service zenro-backup.timer`, then wait until
   `systemctl --user is-active zenro.service zenro-backup.service` prints `inactive` for both (a running backup finishes first).
2. Only to rename the folder: stop if `~/.markhor` exists; otherwise `mv ~/.zenro ~/.markhor`. If `~/.config/markhor/markhor.env`
   already has `MARKHOR_DATA_DIR=` pointing at the old folder, edit it to the new one.
3. Pull, build, run `deploy/linux/install.sh` (same flags). It installs `markhor.service`, `markhor-backup.timer`, `~/.local/bin/markhor`.
4. Verify the store: `markhor device list --data-dir <data>` and
   `ls -l /proc/$(systemctl --user show -p MainPID --value markhor)/fd | grep zenro.sqlite3` names `<data>`;
   check `journalctl --user -u markhor -n 50`.
5. Only then `systemctl --user disable zenro.service zenro-backup.timer` and remove the old units from `~/.config/systemd/user`.

## Phones and desktop

Pairings survive (the bundle ids, Keychain service and ids are unchanged). Reinstall from `apps/ios/Markhor.xcodeproj`
and `apps/android` when convenient. Old paired phones keep working against the new server, and new builds work against
an old server.

## Optional

Rename the GitHub repository (GitHub redirects the old URL), the VPS checkout folder and the Tailscale host name.
The docs still use the current host names (`zenro` SSH alias, tailnet name, `~/zenro` checkout).
