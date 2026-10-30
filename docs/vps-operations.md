# Running Markhor on the VPS

Setup is in [vps.md](vps.md); problems and fixes are in [vps-troubleshooting.md](vps-troubleshooting.md).

## Day to day

`<data>` is the folder the service uses: read `MARKHOR_DATA_DIR` in `~/.config/markhor/markhor.env` (`~/.markhor`, or `~/.zenro` on a box that kept it). Never type a folder that line does not name; a wrong `--data-dir` makes an empty store.

| Task | Command |
|---|---|
| Status | `systemctl --user status markhor` |
| Logs | `journalctl --user -u markhor -f` (follow) · `journalctl --user -u markhor --since "1 hour ago"` · `journalctl --user -u markhor -p warning` (warnings and errors) |
| Pair a new device | `markhor pair --data-dir <data> --host <tailscale-ip>:7420 --name phone` (link works once, 10 min) |
| Devices | `markhor device list --data-dir <data>` · `markhor device rename <id> <name> --data-dir <data>` · `markhor device revoke <id> --data-dir <data>` |
| Reach the Mac through this box | On the Mac: `~/.local/bin/markhor device add vps-hub --hub --data-dir <data> \| ssh zain@zenro '~/.local/bin/markhor peer add mac http://<mac-tailscale-ip>:7420 --data-dir <data>'` (the token goes through the pipe into `peer add`'s stdin; the hub keeps it in `peers.json`, mode 600) |
| Mark an already-paired hub token as the hub | On the Mac: `~/.local/bin/markhor device hub <id> on --data-dir <data>` (`<id>` from `device list`); only a hub-marked device token may drive a move on that machine; a phone, a browser and the host token get 403. Run it once on each machine you paired before this change; a move to or from a machine that has not been marked stops and prints this command |
| Peers | `markhor peer list --data-dir <data>` · `markhor peer remove mac --data-dir <data>` |
| Restart | `systemctl --user restart markhor` (running turns end as "outcome unknown"; nothing is re-sent) |
| Backup now | `markhor backup --data-dir <data> --to ~/markhor-now.db` |

The service logs go to the journal. The pairing link and token go to stdout, which is discarded, so the journal
never holds a token. If `journalctl --user` shows nothing, you may not be in the `systemd-journal` group
(`sudo usermod -aG systemd-journal $USER`, then log in again), or the journal is not stored on disk
(`sudo mkdir -p /var/log/journal && sudo systemctl restart systemd-journald`).

Backups run daily into `<data>/backups` and are kept for 14 days. They stay on the same box; add the
off-site copy below so losing the box doesn't lose your history.

## Moving a chat between machines

Moving needs the hub: this box with the Mac added as a peer (see the peer row above). Open the chat, choose
Move to, read the dry run, then Move. The chat lands in a new worktree on the other machine, on the same
branch, with uncommitted changes applied; the other machine needs the same repo added as a project, and the
branch pushed. The source chat is archived, never deleted, and nothing is written to its folder. If the other
machine sleeps mid move the move waits ("unknown"); Cancel clears the half copy once it is back. The hub asks
again every 30 seconds and after a restart.

## Restore

```bash
systemctl --user stop markhor
```

Check `ls <data>` first: restore needs the existing folder and will not be run against a guessed one.

```bash
markhor restore --data-dir <data> --from <data>/backups/<file>.db
```

```bash
systemctl --user start markhor
```

Restore keeps the old database as `zenro.sqlite3.before-restore-<time>`. Every open browser reloads its view,
because the restore starts a new journal generation.

## Off-site backups (Cloudflare R2)

After each daily backup, `markhor-offsite` compresses the newest snapshot, encrypts it with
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
age-keygen -o markhor-backup.key
```

2. In Cloudflare, under R2:
   - create a bucket, for example `markhor-backups`;
   - add a lifecycle rule that deletes objects after 120 days;
   - add a bucket lock rule that keeps objects for 30 days;
   - create an R2 API token with **Object Read & Write** on that bucket only. Note the access key, the
     secret, and your account ID.
3. On the box, install age and write the config file (mode 600):

```bash
sudo apt install -y age
```

```bash
install -m 600 /dev/null ~/.config/markhor/offsite.env && nano ~/.config/markhor/offsite.env
```

```text
R2_ACCOUNT_ID=<account id>
R2_BUCKET=markhor-backups
R2_ACCESS_KEY_ID=<access key>
R2_SECRET_ACCESS_KEY=<secret>
AGE_RECIPIENT=<the age1... public key printed by age-keygen>
```

4. Test it; the daily job then runs on its own:

```bash
markhor-offsite
```

**Restore from R2:** download the `.gz.age` file from the bucket (under `zenro/<host>/`) to your Mac, then:

```bash
age -d -i markhor-backup.key markhor-<time>.db.gz.age | gunzip > markhor-restore.db
```

Copy `markhor-restore.db` to the box (`scp markhor-restore.db zain@zenro:`) and follow the restore steps above.
