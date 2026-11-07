# Set up Markhor on a VPS

These are the exact steps used for the first box (2026-10-24): a Hetzner **CAX41** (Ampere ARM64, 16 vCPU,
32 GB RAM, 320 GB), Falkenstein, **Ubuntu 26.04**. You reach it only over Tailscale. Running it day to day is in
[vps-operations.md](vps-operations.md); fixes for everything that went wrong are in
[vps-troubleshooting.md](vps-troubleshooting.md).

## 1. Create the server (Hetzner Cloud console)

- Type: Shared, Cost-Optimized, **Arm64**, CAX41. CAX31 (16 GB) works for one or two chats at a time.
- Location: any EU site (the ARM servers are EU-only). Image: Ubuntu 26.04.
- Networking: public **IPv4 and IPv6**. Keep IPv4, because GitHub still has no IPv6 for git.
- SSH key: pick one whose private half is on your Mac (here `moltbot-hetzner` = `~/.ssh/hetzner`).
- Firewall: attach `firewall-tailscale`. **Add one temporary inbound rule: TCP 22 from your own IP**
  (`curl https://api.ipify.org` on the Mac shows it), or you can't SSH in before Tailscale is up.
- Backups: optional (+20%); you can turn them on later in the server's **Backups** tab.

## 2. First SSH, from the Mac's terminal (not the Claude chat box)

```bash
ssh -i ~/.ssh/hetzner root@<public-ipv4>
```

Answer `yes` to the fingerprint question once. The prompt then shows `root@ubuntu-…`; you're on the server.

## 3. Join Tailscale

Tailscale admin → **Machines → Add device → Linux server**. Leave **Tags off** (a tag must be defined in Access
Controls first), Ephemeral off, exit node off, Reusable off. Generate the script, then paste it **on the
server**, and:

```bash
tailscale set --ssh --hostname=markhor
```

Back in the admin page: **markhor → … → Disable key expiry** (otherwise it drops off the tailnet in months).

## 4. Your user, then close the public port

```bash
adduser zain && usermod -aG sudo zain && rsync -a ~/.ssh /home/zain/ && chown -R zain:zain /home/zain/.ssh
```

From the Mac, check that this works:

```bash
ssh zain@markhor
```

Then **delete the temporary TCP 22 rule** in the Hetzner firewall. From now on the box is reachable only from
your tailnet. Do everything below as `zain` over `ssh zain@markhor`.

## 5. Updates and toolchain

```bash
sudo apt update && sudo apt upgrade -y && sudo apt install -y build-essential pkg-config git curl age jq
```

"Not upgrading yet due to phasing" is normal: Ubuntu rolls some packages out gradually.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && . "$HOME/.cargo/env"
```

```bash
curl -fsSL https://deb.nodesource.com/setup_22.x | sudo bash - && sudo apt install -y nodejs && sudo corepack enable pnpm
```

Check: `cargo --version && node --version && pnpm --version`. Answer `Y` once when Corepack offers to download
pnpm. Inside `apps/web`, Corepack uses the pnpm version the project pins.

## 6. Agents

Claude Code and Codex come from npm:

```bash
sudo npm i -g @anthropic-ai/claude-code @openai/codex
```

**OpenCode must be v2.** npm's `opencode-ai` package is the old v1 line, which Markhor doesn't speak. Install
the official 2.0.32 build, checksum-verified (values from the `anomalyco/tap/opencode-v2` Homebrew formula):

```bash
(cd /tmp && curl -fsSLO https://opencode.ai/files/bin/2.0.32/opencode-linux-arm64.tar.gz && echo "c2e4f6c94f2e58a2df99cc647bd37285569600d7435e3796152825d8c9d10382  opencode-linux-arm64.tar.gz" | sha256sum -c -)
```

```bash
mkdir -p /tmp/oc ~/.local/bin && tar -xzf /tmp/opencode-linux-arm64.tar.gz -C /tmp/oc && install -m 755 "$(find /tmp/oc -type f -name opencode | head -n1)" ~/.local/bin/opencode && export PATH="$HOME/.local/bin:$PATH" && hash -r && opencode --version
```

Log in to each one. Each prints a link or code; open it on the Mac:

```bash
claude
```

```bash
codex login --device-auth
```

```bash
opencode auth login opencode
```

Check: `claude --version && codex --version && opencode --version` (OpenCode must say 2.0.32).

## 7. Markhor

The repo is private, so give the box a **read-only deploy key** (it can read only this repo):

```bash
ssh-keygen -t ed25519 -f ~/.ssh/markhor_deploy -N "" -C markhor-vps && printf 'Host github.com\n  IdentityFile ~/.ssh/markhor_deploy\n  IdentitiesOnly yes\n' >> ~/.ssh/config && cat ~/.ssh/markhor_deploy.pub
```

GitHub → markhor → **Settings → Deploy keys → Add deploy key**: paste the printed line, name it `markhor-vps`,
leave **Allow write access** unchecked. Then clone into your home folder:

```bash
cd ~ && git clone git@github.com:zainzafar90/markhor.git && cd markhor
```

```bash
cargo build --release -p markhor-server && (cd apps/web && pnpm install --frozen-lockfile && pnpm build)
```

Run the installer from a shell where `~/.local/bin` is on `PATH`. It records your `PATH` for the service, and
OpenCode lives there:

```bash
deploy/linux/install.sh --harness claude --harness codex --harness opencode
```

It binds to the box's Tailscale IP, enables the `markhor` service and the daily backup, and prints
`http://<tailscale-ip>:7420/#token=…`. Open that link on the Mac and on the phone (Tailscale on); each browser
keeps the token. An iPhone home-screen app pairs separately: paste the link into its "Pairing link or token"
box. A link tapped in another app's in-app browser pairs that browser, not Safari. If it says so, run
`sudo loginctl enable-linger zain` once. Logs: `journalctl --user -u markhor -f`.
Passing `--bind`, `--harness` or `--peer-origin` again replaces that line in `~/.config/markhor/markhor.env`.

**Optional: HTTPS.** In the Tailscale admin console, turn on **MagicDNS** and **HTTPS Certificates** (DNS page), run
`sudo tailscale set --operator=$USER` once on the box, then rerun the installer with `--tailscale-https`. Markhor
moves to `127.0.0.1` and Tailscale serves it at `https://<host>.<tailnet>.ts.net/`. This removes the browser's
"Not Secure" label and enables the phone features that need HTTPS.

**First check:** send one harmless message per agent ("Reply with exactly: pong"), and try one approval
("run `touch markhor-test`" → Allow).

**Upgrade later:** `cd ~/markhor && git pull`, rebuild (step 7), rerun the installer. Your settings in
`~/.config/markhor/markhor.env` are kept. A server installed from a release (`curl -fsSL https://markhor.cc/install | sh`)
updates itself instead: an owner device gets an Update button in the web UI (see
[mac.md, section 7](mac.md#7-publish-a-release)).
