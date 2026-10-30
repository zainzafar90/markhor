# VPS troubleshooting

Every problem below came up during the first setup (2026-10-24), or is checked by the install tests.
Setup is in [vps.md](vps.md).

## Getting in

| Symptom | Cause | Fix |
|---|---|---|
| `ssh root@<ip>` hangs with no output | The Hetzner firewall drops port 22; `firewall-tailscale` only allows Tailscale | Add an inbound rule TCP 22 from your IP (`curl https://api.ipify.org`), and delete it once Tailscale works. Check from the Mac: `nc -vz -G 5 <ip> 22` times out = firewall; `ping <ip>` answers = the box is up |
| SSH asks for a **password** | The Mac offered the wrong key; the server only has the key you picked at creation | `ssh -i ~/.ssh/hetzner root@<ip>`. If even that asks for a password, the server got a different key: set a root password (Hetzner → server → **Rescue → Reset root password**), log in with the **Console** button, and add your key to `~/.ssh/authorized_keys` |
| "Enter passphrase for key" | That's the key's own passphrase, not the server's | Type it, or add the key to the agent: `ssh-add ~/.ssh/hetzner` |
| `tailscale: command not found`, or the install script opens the App Store | The command ran **on the Mac** (prompt shows `~/projects/...`). Commands typed with `!` in the Claude chat also run on the Mac | SSH into the server first; the prompt must show `root@ubuntu-…` or `zain@ubuntu-…` |
| The Tailscale "Add Linux server" page wants a tag | Tags must exist in Access Controls first; a host name isn't a tag | Turn **Tags off** |
| A machine shows **Expired** in Tailscale | Its node key expired (the default is about 6 months) | Re-run `tailscale up` on it; for servers, use **… → Disable key expiry** right after adding them |
| `ssh zain@markhor` doesn't resolve | MagicDNS off, or the Mac's Tailscale app isn't signed in | Use the 100.x address from the Machines page, or sign in to the Mac app |
| Locked out after deleting the port 22 rule | Tailscale is down on the box | Re-add the TCP 22 rule for a few minutes, or use the Hetzner **Console** (set a root password first via **Rescue → Reset root password**) |

## Packages and toolchain

| Symptom | Cause | Fix |
|---|---|---|
| `apt upgrade` says "Not upgrading yet due to phasing" | Ubuntu releases some updates gradually | Nothing to do; they arrive on their own |
| `sudo: preserving the entire environment is not supported, '-E' is ignored` | Ubuntu 26.04's sudo ignores `-E` | Harmless; the NodeSource script doesn't need it |
| A lot of `cargo:rerun-if-env-changed=…` lines after installing Rust | Noise from the shell picking up the new env | Harmless; `cargo --version` should work |
| Corepack asks "Do you want to continue? [Y/n]" | First use downloads pnpm | Answer `Y` once |
| `cargo build` dies with `ld terminated with signal 9 [Killed]` | Out of memory while linking many binaries at once (seen in an 8 GB Docker VM, not on the CAX41) | `CARGO_BUILD_JOBS=4 cargo build --release -p markhor-server` |

## Agents

| Symptom | Cause | Fix |
|---|---|---|
| `opencode auth login opencode` → `Failed to load auth provider metadata … fetch() URL is invalid` | npm's `opencode-ai` is **v1**, and the command is for v2 | `sudo npm rm -g opencode-ai`, then install 2.0.32 from the official tarball (setup step 6) |
| `npm i -g opencode-ai@2.0.32` → `ETARGET` | That npm package never published v2 | Same: use the official tarball |
| `opencode --version` still shows 1.x | The old npm binary comes first on `PATH` | `sudo npm rm -g opencode-ai && hash -r`; `which opencode` must be `~/.local/bin/opencode` |
| An agent works in your shell but Markhor says the binary isn't found | The service's `PATH` was captured without `~/.local/bin` | Fix `PATH=` in `~/.config/markhor/markhor.env`, then `systemctl --user restart markhor` |
| A login link opens nothing on the box | The box has no browser | Open the printed link or code on the Mac; Codex needs `--device-auth` |
| `git clone` asks for a password, then "Password authentication is not supported" | The repo is private, and GitHub dropped password auth for git | Add a read-only deploy key (setup step 7) and clone with `git@github.com:…` |
| `cargo build` says it can't find `Cargo.toml` | The clone checked out the old default branch (before 2026-10-24 the default held only the old plan) | `git fetch --prune && git checkout -B main origin/main` |
| You end up in `/tmp` after installing OpenCode | An older version of the guide's download command did `cd /tmp` | `cd ~`; the guide now runs that step in a subshell |

## Markhor service

| Symptom | Cause | Fix |
|---|---|---|
| `journalctl --user -u markhor` is empty | You can't read the journal, or it isn't stored on disk | See "Logs" in [vps-operations.md](vps-operations.md) |
| The installer ends with "Markhor did not start" | The service failed at startup | `journalctl --user -u markhor -n 50` |
| Markhor won't start: "…the access token would travel unencrypted" | `--bind` was a public address | Use the Tailscale IP (the installer picks it via `tailscale ip -4`); edit `MARKHOR_BIND` in `markhor.env` |
| "another markhor server already owns the data folder" | A second server, or `markhor restore` while it runs | `systemctl --user stop markhor` first |
| `--tailscale-https` says "tailscale serve is not allowed" | Your user may not control Tailscale | `sudo tailscale set --operator=$USER`, then rerun the installer; nothing was changed |
| `--tailscale-https` says "no MagicDNS name" | MagicDNS or HTTPS certificates are off for the tailnet | Turn both on in the Tailscale admin console (DNS page), then rerun |
| The first `https://…ts.net` visit takes a few seconds | Tailscale is fetching the certificate | Wait once; later visits are instant |
| Markhor stops when you log out | User lingering is off | `sudo loginctl enable-linger zain` |
| The phone can't open the link | The phone isn't on the tailnet | Turn Tailscale on in the phone app, with the same account |
| A browser tab shows contract errors after an upgrade | The tab is running the old build | Reload the page |
| After a crash a message says "outcome unknown" | Markhor couldn't prove from the agent's history whether it ran | Check the result yourself, then **Mark done**, **Send again** or **Cancel**. Nothing is re-sent automatically |
| Off-site backup "must be mode 600" | `offsite.env` is readable by others | `chmod 600 ~/.config/markhor/offsite.env` |

## Useful checks

```bash
systemctl --user status markhor markhor-backup.timer
```

```bash
curl -s -H "Authorization: Bearer $(cat ~/.markhor/token)" http://$(tailscale ip -4):7420/v1/environment | jq
```

```bash
markhor pair --data-dir ~/.markhor --host "$(tailscale ip -4):7420"
```
