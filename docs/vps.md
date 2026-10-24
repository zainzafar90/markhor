# Run Zenro on a VPS

Zenro runs headless on a Linux box (tested on Linux ARM64) and you reach it from your Mac and phone
over Tailscale. No public port is opened, and the agents use their own logins on the box.

## 1. The box

- Any Linux ARM64 or x86-64 VPS with systemd (for example a Hetzner CAX ARM64 server). 4 GB RAM is plenty
  for Zenro itself; size it for your builds and agents.
- Create a normal user for your work; don't run Zenro as root.

## 2. Private network

Install [Tailscale](https://tailscale.com/download/linux) on the box, your Mac and your phone, and sign all
three into the same tailnet. Zenro binds to the box's Tailscale address, so only your devices can reach it.
The server refuses public addresses (`0.0.0.0`, a public IP) unless you pass `--allow-public-bind`, because
the token would cross the internet unencrypted.

## 3. Agents

Install and sign in to each agent you want, as your user, on the box:

```bash
claude
```

```bash
codex login
```

```bash
opencode auth login
```

Zenro never handles these logins; it runs the agents exactly as you set them up.

## 4. Build and install

Needs Rust (stable), Node 22 and pnpm on the box.

```bash
git clone https://github.com/zainzafar90/zenro.git && cd zenro
```

```bash
cargo build --release -p zenro-server && (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
```

```bash
deploy/linux/install.sh --harness claude --harness codex --harness opencode
```

The installer:
- copies the binary to `~/.local/bin/zenro` and the UI to `~/.local/share/zenro/web`;
- writes `~/.config/zenro/zenro.env` once (bind address, agents and your `PATH`), and keeps it on upgrades;
- enables the `zenro` user service and a daily backup timer;
- keeps Zenro running after you log out (it may ask you to run `sudo loginctl enable-linger $USER` once);
- prints the pairing link: open it on each device. It stores the token in the browser and removes it from
  the address bar.

To upgrade, pull, build again and rerun the installer.

## 5. Day to day

| Task | Command |
|---|---|
| Status and logs | `systemctl --user status zenro` · `journalctl --user -u zenro -f` |
| Pairing link again | `zenro pair --data-dir ~/.zenro --host <tailscale-ip>:7420` |
| Restart | `systemctl --user restart zenro` (running turns end as "outcome unknown"; nothing is re-sent) |
| Backup now | `zenro backup --data-dir ~/.zenro --to ~/zenro-now.db` |

Backups run daily into `~/.zenro/backups` and are kept for 14 days. They stay on the same box, so copy them
somewhere else (another machine, object storage) if the box itself might be lost.

## 6. Restore

```bash
systemctl --user stop zenro
```

```bash
zenro restore --data-dir ~/.zenro --from ~/.zenro/backups/<file>.db
```

```bash
systemctl --user start zenro
```

Restore keeps the old database as `zenro.sqlite3.before-restore-<time>`. Every open browser reloads its view,
because the restore starts a new journal generation.
