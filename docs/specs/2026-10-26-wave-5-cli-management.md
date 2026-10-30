# Wave 5: CLI management (agent install, update and sign-in state)

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Local CLIs seen
with `--help` only: Claude Code 2.1.310, codex-cli 0.164.0, OpenCode 2.1.4, pi 1.4.0.

## Goal
One Agents page per machine that answers "can this machine run Claude, Codex, OpenCode and pi right now?":
installed, which binary, which version, new enough, signed in. Update with one tap using each CLI's own updater,
and sign in through each CLI's own login, from the phone too. Markhor never touches the agents' credentials.

Depends on: [terminal](2026-10-26-wave-5-terminal.md) (sign-in and install run in a terminal tab). Wave 6
onboarding reuses this page's probes; wave 6 multiple accounts owns account switching.

## Behaviours

B1 (Must). Per agent and machine: status (Ready, Not installed, Too old, Signed out, Unknown), the exact binary path
the adapter will use, version, Markhor's minimum, signed-in state with the account label the CLI shows, whether the
agent is enabled on this server, and when it was checked.
Source: T3 provider status cards (`t3code/apps/server/src/provider/ClaudeProvider.ts:491-512,620`); Zeron
settings (`comet/crates/ui/src/settings/harnesses.rs`).

B2 (Must). Binary lookup is the adapter's: the `MARKHOR_<AGENT>_BIN` override, else the server's PATH. If not found
there, Markhor also looks in the usual install folders (`~/.local/bin`, `~/.claude/local`, `~/.npm-global/bin`,
`~/.bun/bin`, `~/.opencode/bin`, `/opt/homebrew/bin`, `/usr/local/bin`) and reports "found at X, but not on the
server's PATH" with the fix. It does not start using that path by itself.
Source: Zeron searches these folders and a login-shell PATH (`comet/crates/harness/src/claude/mod.rs:249-266`;
`comet/crates/harness/src/codex/mod.rs:90-105`; `comet/crates/harness/src/shell_env.rs:154-156`).

B3 (Must). Version is `<cli> --version` with Markhor's existing 5 s deadline, output capped at 4 KiB, compared with
the adapter's minimum. "Too old" shows the adapter's own upgrade hint.
Source: Markhor `crates/adapter-claude/src/cli-version.rs:7-27`, `crates/adapter-codex/src/codex-version.rs:7-15`,
`crates/adapter-pi/src/pi-version.rs:8-24`, `crates/adapter-opencode/src/ready.rs:14,53`.

B4 (Must). Sign-in state comes from each CLI's own read-only status command: `claude auth status --json`,
`codex login status`, `opencode auth list`, `pi auth check --provider <p> --no-refresh`. Only the state and the
account label are kept.
Source: Zeron reads credential files and the macOS Keychain (`comet/crates/engine/src/agent_accounts.rs:24-38,3381-3430`).
T3 runs an SDK probe query (`ClaudeProvider.ts:339-353`) and Codex `account/read` (`t3code/apps/server/src/provider/CodexProvider.ts:524`).

B5 (Must). Probes run when the page opens, on Refresh, and right after a run ends `signed_out` or is refused as too
old. Results are cached 10 min. No background timer.
Source: T3 refreshes every 5 min (`t3code/packages/contracts/src/settings.ts:875`); Zeron checks every 6 h plus a
5 min stat check (`comet/crates/engine/src/harness_updates.rs:27-28,42`). Markhor has `EndReason::SignedOut`
(`crates/contract/src/run-end.rs:10`).

B6 (Must). Update runs the CLI's own updater as a fixed command: `claude update`, `codex update`, `opencode upgrade`,
`pi update --self`. It runs in its own process group with a 10 min limit; its output streams to the page (32 KiB
tail). After it, the version is probed again. Outcomes: Updated (old → new), Already latest, Failed (exit code and
last line), Unknown (timed out: "may have finished; Refresh to check").
Source: T3 uses the same native updaters (`t3code/packages/provider-core/src/server/maintenanceResolver.ts:425-570`),
5 min limit, 10 KB tail, re-probe (`t3code/apps/server/src/provider/providerMaintenanceRunner.ts:44-50,451-515`).

B7 (Must). Update is refused while any run of that agent is active on that machine ("Codex is running in 2 chats").
During an update, new runs of that agent wait in the queue, and its parked warm processes are released first.
Source: Zeron waits for an idle lease (`harness_updates.rs:946-978,1280-1300`). T3 does not restart running chats
(`t3code/docs/user/updating.md:126-128`).

B8 (Must). Sign in opens a terminal tab in the home folder running the CLI's login: `claude auth login`,
`codex login --device-auth`, `opencode auth login`, pi's provider login. The URL and code show there, so it works
on a headless VPS from the phone. Markhor never reads, relays or stores the token. Without terminal access the page
shows the command to run on the host.
Source: Zeron runs Claude OAuth from its own UI with its own callback (`agent_accounts.rs:1607-1680`) and scrapes
`codex login` output (`:1950-2065`). T3 asks users to run the login on the host (`t3code/docs/user/install.md:137-146`).

B9 (Should). Not installed: show the official install command for that OS with "Open in terminal", which puts it on
the prompt line, not run.
Source: Zeron runs `curl … | bash` itself (`comet/crates/harness/src/install.rs:50-100,254-300`).

B10 (Should). "Update available": on Refresh only, ask the CLI's package source for the latest version (npm registry
or GitHub releases), 4 s timeout, cached 1 h, with an off switch.
Source: T3 npm `latest` with 4 s timeout and 1 h cache (`maintenanceResolver.ts:36,821-835`;
`t3code/packages/provider-core/src/server/ProviderLatestVersions.ts:8-9`).

B11 (Should). On the hub, the page lists every paired machine. Update and sign-in act on that machine only.

B12 (Later). Auto-update when idle, rollback to a kept version (Claude keeps old versions), package-manager updates
(npm, brew), a compatibility hold list, updating Markhor itself.

## Markhor today
- Each adapter resolves its binary from `MARKHOR_<AGENT>_BIN` or PATH (`crates/adapter-claude/src/claude-binary.rs:6-37`)
  and refuses a too-old CLI with an upgrade hint (B3 sources). An unreadable version starts anyway (`cli-version.rs:13-20`).
- Agents are enabled per server by `--harness` flags at start (`crates/server/src/serve-cli.rs:45-50`).
- No page shows versions or sign-in. A signed-out run ends with `signed_out` and the user learns at send time.
- Warm parked agent processes exist (`crates/server/src/warm/warm-park.rs`).

## Edge cases
- launchd and systemd give the server a short PATH. B2's "found but not on PATH" is the common case on a fresh Mac.
- npm-owned CLIs: `codex update` may need write access to a global prefix. A permission error is shown as is;
  Markhor never uses sudo.
- Update while a parked agent holds the old binary: B7 releases it first.
- Phone: sign-in uses the terminal's paste (B8). Device-code logins suit the phone best.
- Mac asleep: its card shows "Mac offline" from the hub.
- Crash mid-update: the update row is `unknown` at boot; the version is re-probed on next open.
- Agent quirks: OpenCode reports several providers; the card shows each provider's state. pi checks one provider at
  a time. Claude's status JSON shape may change; an unparsable reply is Unknown, never Signed in.
- Two devices press Update: the second sees "update already running" and follows its output.

## Performance budget (S45)
| What | Target | How measured |
| --- | --- | --- |
| Page open, 4 agents, cold (probes in parallel) | ≤ 2 s; each probe ≤ 5 s cap | S45 with fake CLIs |
| Page open, cached | ≤ 100 ms | S45 |
| Idle | 0 probes, 0 timers | S6 trace |
| Update output to screen | ≤ 500 ms behind the process | S45 fake updater |

Bench group `agents` in `tools/bench/src/bench-groups.ts`.

## Their bugs to avoid
- Zeron reads `~/.claude/.credentials.json`, `auth.json` and the Keychain (`agent_accounts.rs:24-38,3381-3430`).
  Lesson: B4 status commands only.
- Zeron and T3 poll forever (6 h, 5 min). Lesson: B5 on demand.
- Zeron runs installer scripts piped to a shell (`install.rs:254-300`). Lesson: B9 shows, the user runs.

## Left out on purpose
Zeron's 4,723-line update engine with package-manager ownership, Homebrew and tarball installs
(`comet/crates/engine/src/harness_updates.rs`, `harness_updates/ownership.rs`), its compatibility feed, and its
account slots (wave 6). T3's managed Codex download and server self-update (`t3code/docs/internals/server-updates.md`).

## Hard constraints
- Never read agent credential files or the Keychain. Never run commands that print secrets (`opencode auth export`,
  `pi auth … --credentials`, `print-api-key`, `print-bearer-token`).
- Status output is parsed in memory; raw output is never stored or logged.
- Updater and status commands are fixed argument lists with no shell and no user text. No sudo.
- No update while that agent runs (B7). Sign-in happens only in the CLI's own login (B8).
- Running each CLI's login from Markhor needs Zain's OK (AGENTS.md: no auth changes without it).
- Files named `agent-cli-*`, each under 200 lines.

## Acceptance checklist
- [ ] A missing, a too-old and a signed-out fake CLI each show the right status and fix (B1 to B4).
- [ ] A CLI only in `~/.local/bin` shows "not on the server's PATH" (B2).
- [ ] Opening the page twice in 10 min runs the probes once (B5).
- [ ] Update with a running chat is refused; update with none streams output and re-probes (B6, B7).
- [ ] Sign in opens a terminal running the login; no token passes through Markhor (B8).
- [ ] grep of logs and the database after a session shows no status output (Hard constraints).

## Not verified
- Exact output of `claude auth status --json`, `codex login status`, `opencode auth list` and `pi auth check`; none
  were run (nothing live). Whether `opencode auth list` prints any secret.
- Whether `codex update` works for npm-installed Codex or only standalone installs.
