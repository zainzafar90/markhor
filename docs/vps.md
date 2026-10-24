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

Backups run daily into `~/.zenro/backups` and are kept for 14 days. They stay on the same box; add the
off-site copy below so losing the box doesn't lose your history.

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

## 7. Off-site backups (Cloudflare R2)

After each daily backup, `zenro-offsite` compresses the newest snapshot, encrypts it with
[age](https://age-encryption.org) and uploads it to R2. Your history can contain code and pasted secrets, so:

- **Encrypted on the box, to a public key.** The VPS never holds the key that decrypts backups, so even a
  compromised box can't read old ones. Cloudflare only ever sees ciphertext.
- **A token for one bucket.** The box's token can touch only the backup bucket.
- **Nothing is deleted by the box.** Old copies expire through a bucket rule, and a bucket lock stops anyone
  holding the token from deleting recent ones early.

**Set up once:**

1. On your Mac, make the key pair. Keep the private key in your password manager; losing it means losing
   the backups.

```bash
age-keygen -o zenro-backup.key
```

2. In Cloudflare, under R2:
   - create a bucket, for example `zenro-backups`;
   - add a lifecycle rule that deletes objects after 120 days;
   - add a bucket lock rule that keeps objects for 30 days;
   - create an R2 API token with **Object Read & Write** on that bucket only. Note the access key, the
     secret, and your account ID.
3. On the box, install age and write the config file (mode 600):

```bash
sudo apt install -y age
```

```bash
install -m 600 /dev/null ~/.config/zenro/offsite.env && nano ~/.config/zenro/offsite.env
```

```text
R2_ACCOUNT_ID=<account id>
R2_BUCKET=zenro-backups
R2_ACCESS_KEY_ID=<access key>
R2_SECRET_ACCESS_KEY=<secret>
AGE_RECIPIENT=<the age1... public key printed by age-keygen>
```

4. Test it; the daily job then runs on its own:

```bash
zenro-offsite
```

**Restore from R2:** download the `.gz.age` file from the bucket (under `zenro/<host>/`) to your Mac, then:

```bash
age -d -i zenro-backup.key zenro-<time>.db.gz.age | gunzip > zenro-restore.db
```

Copy `zenro-restore.db` to the box and follow the restore steps above.
