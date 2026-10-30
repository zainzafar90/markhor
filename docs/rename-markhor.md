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
| Browser `zenro.*` keys (also `<origin>\|zenro.*` peer keys) | Copied to `markhor.*` on first load. An old value that differs from the new one is kept (drafts are merged, nothing is dropped); a failed copy leaves the old key readable. `zenro.token` is kept updated for old desktop shells. |
| `zenro-worktrees=1`, `zenro-summary=1`, `X-Zenro-Worktrees` | Accepted by the server. New web and phone clients send both spellings. |
| `/__zenro/enter`, `__zenro` cookies | The server still returns `/__zenro/enter` and accepts both paths; both cookie prefixes are stripped and reserved. |
| Device tokens | New tokens still start `zenro_` (an old server or peer accepts them); `markhor_` tokens are accepted too. |
| `local.zenro.plist` | The desktop app finds it when `local.markhor.plist` is absent. |
| Saved desktop `local_server` paths | The old default binary and web folder are swapped for the new ones; custom paths stay. |
| Backups | `zenro-*.db` and `markhor-*.db` are both pruned and uploaded (newest by timestamp). |

## Never renamed

Ids and stored data keep their old spelling so old and new builds agree: hash domains (`zenro-send-again`,
`zenro-retry-failed`, `zenro-steer-run`, `zenro-steer-command`, `zenro.cmd.v1` and every other `zenro.*.vN`),
the Claude MCP server name `zenro` (tools are `mcp__zenro__*`), the bundle id and `applicationId` `local.zenro.mobile`, the Keychain service, the Tauri id `local.zenro.desktop`,
the data-folder files (`zenro.sqlite3`, `zenro.lock`, `zenro.backup`), the `zenro/` branch prefix, `refs/zenro/`,
`.zenro-worktrees`, `.zenro-save-*`, `.zenro-restore-*`, the offsite backup key prefix and the push notice tags.

## Choose the data folder first

The installers pick the data folder once, when they run, and write it into the service (`--data-dir`; on Linux as
`MARKHOR_DATA_DIR` in `~/.config/markhor/markhor.env`, shared by the service and the backup job, and kept on reruns): `~/.markhor`
if it exists, otherwise `~/.zenro`. So decide before installing:

- **Keep `~/.zenro`** (simplest): change nothing. Markhor keeps using it.
- **Rename it**: move it while the old server is stopped and **before** installing (step 2 below).

Never move the folder while a server is running, and never create an empty `~/.markhor` next to a `~/.zenro` you
still use. After the switch, run `markhor` commands (`pair`, `device`, `peer`) without `--data-dir`, or with the
folder you chose.

## Steps (Mac)

1. Stop the old server: `launchctl bootout gui/$(id -u)/local.zenro`.
2. Only if you chose to rename the folder: `mv ~/.zenro ~/.markhor`.
3. Build and install: build `target/release/markhor` and `apps/web/dist`, then run `deploy/macos/install.sh`
   (add the flags you used before, or let it copy them from `~/.config/zenro/zenro.env`). It installs
   `~/.local/bin/markhor`, writes `~/Library/LaunchAgents/local.markhor.plist` with the chosen folder, and starts it.
4. Check: `launchctl print gui/$(id -u)/local.markhor`, then open the pairing link the installer prints.
5. When happy, remove the old pieces yourself: `rm ~/Library/LaunchAgents/local.zenro.plist ~/.local/bin/zenro`.

## Steps (VPS)

1. `systemctl --user stop zenro.service zenro-backup.timer` and `systemctl --user disable zenro.service zenro-backup.timer`.
2. Only if you chose to rename the folder: `mv ~/.zenro ~/.markhor`.
3. Pull, build, and run `deploy/linux/install.sh` (same flags as before). It installs `markhor.service`,
   `markhor-backup.timer` and `~/.local/bin/markhor` for the chosen folder.
4. Check `journalctl --user -u markhor -n 50`, then remove the old units from `~/.config/systemd/user`.

## Phones and desktop

Pairings survive (the bundle ids, Keychain service and ids are unchanged). Reinstall from `apps/ios/Markhor.xcodeproj`
and `apps/android` when convenient. Old paired phones keep working against the new server, and new builds work against
an old server.

## Optional

Rename the GitHub repository (GitHub redirects the old URL), the VPS checkout folder and the Tailscale host name.
The docs still use the current host names (`zenro` SSH alias, tailnet name, `~/zenro` checkout).
