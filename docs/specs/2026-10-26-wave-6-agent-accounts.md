# Wave 6: Multiple accounts per agent

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416. Nothing was run live.
No credential file or Keychain item was opened.

## Goal
Use two or more logins of one agent on one machine (for example a work and a personal Claude plan) and pick one per
chat. When one account hits its limit, carry on with another in one tap. Markhor never reads, copies, moves or writes a
credential: each account is its own agent config folder, and the agent's own login fills it.

Depends on: wave 5 [CLI management](2026-10-26-wave-5-cli-management.md) (owner of sign-in through the CLI's login in
a terminal tab, and of the signed-in probe; it says "wave 6 multiple accounts owns account switching"), wave 5
[terminal](2026-10-26-wave-5-terminal.md), [continue in another agent](2026-10-26-wave-6-continue-in-agent.md) (an
account change mid-chat is a continue).

## Behaviours

B1 (Must). An account is: agent, a label ("Work"), and a config folder on that machine. The Default account is the
agent exactly as today, with no override, so nothing changes for anyone who adds no account. Extra accounts get a
folder Markhor creates under its data dir (`accounts/<agent>/<id>/`), or a folder the user already has.
Source: T3 "provider instances" with a home per instance (`t3code/packages/contracts/src/providerInstance.ts:22-83`;
`settings.ts:596-632,672-680`).

B2 (Must). Each spawn for that account sets one variable: Claude `CLAUDE_CONFIG_DIR`, Codex `CODEX_HOME`, pi
`PI_CODING_AGENT_DIR`. `HOME` is never changed. OpenCode is Later (its login lives in its data dir; to check).
Source: T3 comment "Changing HOME hides macOS Keychain credentials; use CLAUDE_CONFIG_DIR to keep login access"
(`t3code/apps/server/src/provider/Drivers/ClaudeHome.ts:40`). Claude names its Keychain item per config folder, so
accounts don't collide (Zeron reads it as `Claude Code-credentials-<8 hex of sha256(dir)>`,
`comet/crates/engine/src/agent_accounts.rs:331-343`).

B3 (Must). Sign in to an account opens wave 5's sign-in terminal with that account's variable set, running the CLI's
own login (`claude auth login`, `codex login --device-auth`, pi's provider login). The account card then shows the
CLI's status for that folder: Signed in as <label the CLI prints>, Signed out, or Unknown.
Source: wave 5 CLI management B4 and B8. Zeron instead runs Claude's OAuth itself with Claude Code's client id
(`agent_accounts.rs:117-131,1601-1680`).

B4 (Must). Account per chat. A new chat takes the project's default account, else the agent's default. The picker
shows the account next to the model ("Claude · Work"). Changing the account later is a switch in the same chat
(continue-in-agent B11): the native session lives in the old account's folder, so the new account starts its own
session seeded with the brief, under a "Switched to Claude · Personal" divider.
Source: T3 pins `instanceId` per thread and makes a new session with a handoff when homes differ
(`t3code/packages/contracts/src/modelSelection.ts:10`; `t3code/apps/server/src/orchestration-v2/ProviderSessionTransitionPolicy.ts:16`).
Zeron has one global live login per agent, swapped for everyone (`agent_accounts.rs:1120-1178`).

B5 (Must). Usage limits are kept per account: the usage page and the limit chip read "Claude · Work: 92% · resets
14:00". A run that ends on a limit shows "Limit reached on Work · resets 14:00", with "Continue on Personal" when
another signed-in account of that agent exists.
Source: Zeron detects limits by error text (`comet/crates/proto/src/run_errors.rs:48-82`) and offers only "Log in".
Markhor keys limits by agent today (`crates/contract/src/usage-limits.rs:22-28`).

B6 (Must). Adding, renaming or signing out an account never touches running chats. A parked warm process belongs to
its account and is released if that account is signed out. Removing an account that has chats is refused ("4 chats
use Work; archive them first"). Removing never deletes the folder; it says where the folder is.
Source: T3 stops every session of an instance on a credential change ("Provider sign-in changed.",
`t3code/apps/server/src/provider/ProviderAuthService.ts:144`). Zeron: "Account changes affect new sessions"
(`comet/crates/ui/src/settings/accounts.rs:2337`).

B7 (Must). A fresh Claude config folder has none of the user's `~/.claude` settings, memory file, agents, commands
or MCP servers. The add dialog says so and lists what the new account will lack. It does not copy anything.

B8 (Should). Session import (wave 2) lists sessions from each account's folder, labelled by account.

B9 (Should). "Resume at reset" on a limit-ended chat: one queued "Continue where you left off." at the reset time,
off by default, cancelable. Depends on wave 5 [scheduled tasks](2026-10-26-wave-5-scheduled-tasks.md) for the timer.
Source: T3 `UsageLimitRecoveryWorker` (`t3code/apps/server/src/orchestration-v2/UsageLimitRecoveryWorker.ts:11-71`,
text at `:66`), both settings default false (`t3code/packages/contracts/src/settings.ts:1167-1168`).

B10 (Later). Auto-continue on another account at a limit (neither product does it). Shared native sessions between
Codex accounts through a shadow home (T3 symlinks all but `auth.json` and `models_cache.json`,
`t3code/apps/server/src/provider/Drivers/CodexHomeLayout.ts:31`). OpenCode accounts. Linking the user's Claude
settings into account folders (open question).

## Markhor today
- Agents run with the server's environment. The Claude adapter reads `CLAUDE_CONFIG_DIR` only to find transcripts
  (`crates/adapter-claude/src/adapter-build.rs:17`, `transcript.rs:13-24`); Codex reads `CODEX_HOME` for sessions
  (`crates/adapter-codex/src/session-store.rs:12,37`); pi has `PI_CODING_AGENT_DIR` (`crates/adapter-pi/src/session-file.rs:7-8`).
- `TurnRequest` has no account or environment field (`crates/contract/src/adapter.rs:31-55`). Limits are per agent
  (`usage-limits.rs:22-28`). A run can end `signed_out` (`crates/contract/src/run-end.rs:10`).
- No account concept. The only "account" code is Codex's `account/read` and `account/rateLimits/read` for the plan
  label and limits (`crates/adapter-codex/src/app-server-probe.rs:129-137`, `rate-limits.rs:13-25`).

## Edge cases
- VPS vs Mac: accounts are per machine. A Mac account is never offered for a VPS chat. Nothing syncs.
- Phone: device-code logins (`codex login --device-auth`) suit the phone; Claude's login shows a URL to open.
- Two devices: account cards are server data; both devices see the same state.
- Crash: an account row is written before its folder is made; a folder with no row is listed as "found, not added".
- Same login in two folders: allowed; the cards show the same label, and limits are then shared upstream.
- Claude on macOS may take a while to see a new login (Zeron's note, `accounts.rs:2337`); the status probe says
  Unknown rather than Signed out until it answers.
- Agent quirks: Codex keeps sessions under `CODEX_HOME/sessions`, so resume and import follow the account. Claude
  transcripts move with `CLAUDE_CONFIG_DIR`, so the rewind cut reader must use the chat's account folder.

## Performance budget (S52)
| What | Target | How measured |
| --- | --- | --- |
| Spawn overhead of an account vs Default | ≤ 1 ms (one env var) | S52, fake adapter |
| Account list read | p95 ≤ 50 ms with 6 accounts, probes cached | S52 |
| Idle cost | 0: no timer, no watcher | S6 unchanged |

## Their bugs to avoid
- Zeron overwrites the live native credential store and `~/.claude.json` on every switch (`agent_accounts.rs:1238-1298`),
  passes the whole credential JSON to `security` on the command line, visible in `ps` (`:3521-3530`), and refreshes
  tokens itself with Claude Code's client id (`:3300-3330`). Lesson: B1 to B3, nothing touches credentials.
- T3 moves raw ChatGPT access and refresh tokens between environments over RPC (`t3code/packages/contracts/src/providerSetup.ts:215-230`).
  Lesson: accounts never cross machines.
- T3 reads `<configDir>/.credentials.json` for reset credits (`t3code/apps/server/src/provider/claudeResetCredits.ts:14-15`).

## Left out on purpose
Zeron's slot swap, its own OAuth and usage endpoints (`agent_accounts.rs:121-135`), T3's managed ChatGPT OAuth and
token broker (`CodexManagedRuntime.ts:22-136`). Each needs Markhor to hold credentials.

## Hard constraints
- Never read, copy, move, log or store a credential or token (AGENTS.md). The Default account is unchanged behaviour.
- Running agents with a different config folder changes how Zain's native agent logins are used: Zain's OK before
  building (AGENTS.md: no auth change without it). Open question 3 in the index.
- Account on `TurnRequest`, per-account limits and the account rows are contract and schema changes for the integrator.
- Files named `account-*`, under 200 lines.

## Acceptance checklist
- [ ] With no accounts added, every spawn's environment is byte-identical to today (B1).
- [ ] An extra account's spawn sets only its one variable (B2); sign-in runs in the terminal with it (B3).
- [ ] Changing a chat's account switches in the same chat with a divider and a fresh seeded session (B4).
- [ ] Limits show per account; "Continue on Personal" appears on a limit end (B5).
- [ ] Sign-out or remove never touches running chats; remove with chats is refused (B6).
- [ ] A test asserts no Markhor code path opens a file named `.credentials.json` or `auth.json`.

## Not verified
- That `claude auth status --json`, `codex login status` and `pi auth check` honour the folder variable. No live run.
- Claude's Keychain naming per folder is taken from Zeron's code, not from Claude Code itself.
- Where OpenCode 2.1.4 keeps its login.
