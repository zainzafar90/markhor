# Self-update and rollback on a real macOS VM (2026-11-15)

Result: every step held on macOS 15.7 arm64 with the real macOS installer and launchd. No product bug found. One docs gap (step 2) is fixed in `docs/mac.md`. The Linux record is `2026-11-15-rollback-test.md`.

## Setup

- VM: Tart 2.41.1 (installed from the `openai/tools` tap; `cirruslabs/cli` no longer carries it), image `ghcr.io/cirruslabs/macos-sequoia-base:latest` (macOS 15.7.7, 25 GB download, 33 GB in the cache), default `admin` user, no Apple ID, 4 CPU 6 GB. VM, image cache, keys and builds were deleted afterwards.
- Keys: a throwaway P-256 pair from `deploy/release/update-key-create.sh`; a second pair signed the bad release.
- Builds: not the full `release.sh` (it also builds Linux and the desktop app). A narrow copy of its macOS server part: web build, `cargo build --release -p markhor-server` for `aarch64` and `x86_64` apple-darwin, `lipo` universal, ad-hoc `codesign`, the same package layout minus `Markhor.app`, `tar` without Apple metadata, `shasum`, `update-sign.sh`. Names from `MARKHOR_RELEASE_TAG`. Both baked the test public key.
- A = `31b5dcd16`, `v0.9.0`, schema 77. B = `35d9016bd` (main, includes the second-rollback refusal), `v0.9.1`, schema 78. A third package of B was signed by the other key.
- Files went in over `tart exec -i` (tar on stdin). Fake release: Python on `127.0.0.1:8099` in the VM serving `/releases/latest` and `/releases/latest/download/<file>`, switching release by a file. Server started with `--harness fake`, bound `127.0.0.1:7420` (no Tailscale).

## Steps

1. Install A: `./install.sh --harness fake --bind 127.0.0.1:7420` ran clean (launchd agent `local.markhor`, backup agent, pair link). Seed through the HTTP API: 1 project, 3 chats, 9 blocks, schema 77.
2. `MARKHOR_RELEASES_URL` in `markhor.env` alone did nothing. The launchd plist holds a copy of the settings, `launchctl kickstart -k` does not re-read the file, and the server went to GitHub (`latest v0.4.0`). Rerunning the installer (flags kept) rewrote the plist and it worked. Docs fixed.
3. Update: `POST /v1/update/check`, `/install` (202) with the VM's own token: `downloading`, `restarting`, `updated v0.9.1` in about 12 s. Log: `update downloaded and verified; installing`, `migrated database schema from=77 to=78`, `update installed`. Binary and web hashes changed to B's, schema 78, same 3 chats and 9 blocks, integrity ok. `update/rollback/` held A's binary (hash matched A), A's database and `rollback.json`. `install.log` empty.
4. Wrote a 4th chat on B. `markhor rollback` with the server running: refused, "another markhor server already owns the data folder". `launchctl bootout gui/501/local.markhor`, then `markhor rollback`: binary hash is A's, schema 77, exactly the 3 old chats and 9 blocks, replaced database kept as `markhor.sqlite3.before-restore-<time>`. `launchctl bootstrap` and the server served on A at once (`current v0.9.0`); a new chat on A worked.
   - Second rollback: refused ("already rolled back ... nothing was changed", exit 1) when run with B's binary. Run with A's binary (the installed one after a rollback, from before `35d9016bd`) it was not refused and re-applied the copy. Expected for an old binary; the refusal only exists in builds with the fix.
5. Update to B again: `updated v0.9.1`, migrated 77 to 78, all 4 chats present (3 old plus the one written on A), the rolled-back marker cleared, new `rollback.json` written.
6. Failure paths:
   - B signed by the other key: install failed at once, "not signed with this build's key; nothing was installed"; binary and schema unchanged, `can_install` stayed true.
   - `markhor rollback --data-dir <empty folder>`: "no previous version is kept; nothing to roll back", exit 1.

## macOS notes

- Installer `cp -Rpn` merge of old web chunks: no warning on BSD `cp` (the Linux run had a uutils warning). All 626 of A's assets were in the live web folder after updating to B.
- `launchctl bootout` then `bootstrap`: no retries seen needed from the outside; the whole update restart took seconds and the new server answered 200 within 1 s of bootstrap on rollback.
- Gatekeeper: not really tested. The VM image has `spctl` assessments disabled, and the server's own download carries no quarantine flag anyway (the package only had `com.apple.provenance`). The ad-hoc signed universal binary ran on arm64 without a prompt.
- Menu bar app: the packages had no `Markhor.app`, so the installer skipped it silently; nothing broke. The desktop app was not built or tested.
- The VM guest logged in `admin` had a GUI launchd session (`gui/501`), which the installer needs.

## Not tested

The full `release.sh`, the real GitHub source, a real agent, the web Update button, Tailscale, Intel hardware (universal binary was built, run only as arm64), and the desktop app.
