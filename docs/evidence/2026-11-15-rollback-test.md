# Self-update and rollback on a real Linux VM (2026-11-15)

Result: every step held on Linux arm64. No bug found, no product change. The macOS installer path was not run.

## Setup

- VM: Lima 2.1.4, Ubuntu 26.04 arm64 cloud image (default template, systemd, no host mounts, containerd off), name `markhor-rollback-test`, deleted afterwards. Installed with apt: `sqlite3`, `socat`.
- Throwaway P-256 key pair from `deploy/release/update-key-create.sh`; a second pair signed the bad release. Both deleted.
- Builds: a narrow copy of the Linux part of `scripts/release/release.sh` (web build, `cargo zigbuild --release -p markhor-server --target aarch64-unknown-linux-musl`, the same `pack` layout, `update-sign.sh`). The full script was not used: it also builds macOS universal and the desktop app and needs a clean tag. Release names come from `MARKHOR_RELEASE_TAG`, since `v0.9.0-rbtest-a` does not parse as a release tag.
- A = `31b5dcd16`, tag `v0.9.0`, schema 77 (the commit before `70f79e3ff`, which added schema 78 for the shelf setting). B = `5a2393b6b` (main), tag `v0.9.1`, schema 78. Both baked the test public key.
- Fake release: a small Python server on `127.0.0.1:8099` in the VM serving `/releases/latest` and `/releases/latest/download/<file>` with `.sha256` and `.sha256.sig`. `MARKHOR_RELEASES_URL=http://127.0.0.1:8099` in `markhor.env`. The server was started with `--harness fake`.

## Steps

1. Install A: `tar xzf` the package, `./install.sh --harness fake`. Service up, `GET /v1/update` reports `current v0.9.0`, schema 77.
2. Seed (fake harness): 1 project, 3 chats, 5 user messages, 15 blocks.
3. Update: advertise B, `POST /v1/update/check` then `POST /v1/update/install` with the VM's own token (HTTP 202). Status went `downloading` then `updated v0.9.1`. Log: `update downloaded and verified; installing`, `migrated database schema from=77 to=78`, `update installed version="v0.9.1"`. Binary hash changed to B's, web folder is B's. Counts after: schema 78, same 3 chats, 15 blocks, 5 user messages. `update/rollback/` held A's binary, A's database copy and `rollback.json` (`version v0.9.0`). Installer log had one line: `cp: warning: behavior of -n is non-portable` (uutils coreutils on Ubuntu 26.04; harmless, the copy is `|| true`).
4. Wrote a 4th chat (2 messages) on B, then ran `markhor rollback` with the server running: refused, "another markhor server already owns the data folder; stop that server before rolling back".
5. Stopped the server, `markhor rollback`: "rolled back to v0.9.0 ... the replaced database is kept at ...sqlite3.before-restore-<time>". Binary hash equals A's. Database schema 77 with exactly the 3 pre-update chats and 15 blocks, `integrity_check` ok. Service started on A (`current v0.9.0`, journal generation went 1 to 2). A new chat and message on A worked.
6. Second update after rollback: check, install, `updated v0.9.1`, migrated 77 to 78, all 4 chats present (3 old plus the one written on A after rollback). Not blocked by the leftovers.
7. Failure paths:
   - Second rollback (to A again) worked from the second update's copy.
   - Bad signature (B's package signed by the other key): install failed at once, "The update is not signed with this build's key; nothing was installed"; binary hash and schema unchanged, `can_install` stayed true.
   - `markhor rollback --data-dir <empty folder>`: "no previous version is kept; nothing to roll back", exit 1.

## What rollback loses (by design, confirmed)

- Everything written between the update and the rollback: here the whole 4th chat (2 messages). It is not merged back; the replaced database is kept as `markhor.sqlite3.before-restore-<time>` and can be read by hand.
- The web UI stays at B (web folder is not kept), so the rolled-back server serves B's web build. The `index.html` hash matched B's.
- Checkpoint git objects and attachments from lost chats stay on disk (harmless, unreferenced).
- Not rolled back: `devices.json` (pairings), `token`, the env file.

## Notes

- `POST /v1/update/check` is skipped inside 60 s of the last check (`RECHECK_FLOOR_SECS`); I restarted the service to force a fresh read of the fake release. Not a bug.
- The kept copy is not consumed by a rollback. Running `markhor rollback` a second time later, with no update between, would put the old copy over a database that has had new work. Seen working as designed in step 7 (it used the second update's copy), but nothing warns about it.

## Not tested

- macOS installer path (`deploy/macos/install.sh`, launchd, app bundle): needs a macOS VM or a second Mac.
- A real signed release built by the full `release.sh`, the real GitHub source, a real agent, the web UI "Update" button (the owner route was called directly).
