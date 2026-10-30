# Wave 6: Onboarding (1 of 2): the flow

2026-10-26. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @17d6416.
Part 2, [look and feel](2026-10-26-wave-6-onboarding-look.md), holds the motion, layout, copy and keyboard rules.

## Goal
A first run that feels like Zeron's: a calm, short, centred flow where every choice applies at once and the last
screen says what is ready. In under two minutes Zain (or anyone installing Markhor) sees which machines are connected,
which agents can run on each, has a project, and starts a chat. Nothing is required except reaching one server.

Depends on: wave 5 [CLI management](2026-10-26-wave-5-cli-management.md) (owner of the agent probes and sign-in
terminal; "wave 6 onboarding reuses this page's probes"), wave 2 [import sessions](2026-10-25-wave-2-import-sessions.md)
(project import), the existing auth gate (unchanged).

## Behaviours

B1 (Must). Steps, in order. Welcome and Done are not counted in the progress.
| # | Step | Does | Skippable |
|---|---|---|---|
| 0 | Welcome | Logo, one line, "Get started" | no |
| 1 | Look | Light, dark or system, then a theme; applied and saved on click | Continue |
| 2 | Machines | This server and the hub's peers with status; how to add one | yes |
| 3 | Agents | Per machine: Ready, Signed out, Too old, Not installed, with the fix | yes, always |
| 4 | Project | Add a folder, or import Claude/Codex sessions found on a machine | yes |
| 5 | Done | Summary card; "Start a chat" or "Add a project" + "I'll do this later" | no |
Source: Zeron's steps are Welcome, Appearance, Sync, GitHub (signed in only), Providers, Done
(`comet/crates/ui/src/onboarding.rs:34-43`), counted 1 to 3 or 1 to 4 (`:83-96`). T3's are Connect, Agents,
Projects (`t3code/apps/web/src/components/onboarding/WelcomeWizard.tsx:107`).

B2 (Must). The agent scan for every known machine starts when Look opens, one step early, so Agents is filled on
arrival. A rescan keeps the old list on screen and dims it.
Source: Zeron "Look for agents a step early, so the list is there on arrival." (`onboarding.rs:264-271`) and keeps
the list while rescanning (`onboarding.rs:302-303`; `comet/crates/ui/src/settings/harnesses.rs:300-315`).

B3 (Must). Agents counts an agent as ready only if it is installed, new enough and signed in (wave 5 status B1).
"Continue" is enabled when at least one machine has one ready agent. Otherwise it stays enabled as "Continue
without an agent" with the reason on one line ("No agent is signed in yet; chats can't run until one is"). "Skip"
is visible from the first frame, even while the scan runs. A scan that takes over 5 s for a machine shows "Still
checking <machine>…" and lets the user go on.
Source: Zeron counts installed only (`onboarding.rs:133-150`), shows Skip only after the scan ends
(`onboarding.rs:1351-1365`), and greys Continue to 0.35 with no reason (`onboarding.rs:642-652`).

B4 (Must). Each agent row has its fix in place: "Sign in" opens wave 5's sign-in terminal on that machine; "Too
old" shows the update button; "Not installed" shows the install command to copy. Markhor does not install agents.
Source: T3 opens a terminal with the command typed for the user to run (`WelcomeWizard.tsx:1008-1169`;
`t3code/apps/web/src/onboarding/providerReadiness.logic.ts:74-115`). Zeron installs CLIs itself with a
15 min deadline (`comet/crates/harness/src/install.rs:12`).

B5 (Must). Machines lists the page's server and every hub peer with online/asleep status. "Add a machine" shows the
two commands from `docs/vps-operations.md:12` (mint on the new machine, add on the hub) with copy buttons, then
re-checks. No pairing or token logic changes.
Source: Zeron's Sync step signs in to a cloud account (`onboarding.rs:1034-1090`). T3 pairs with a link or QR
(`WelcomeWizard.tsx:541-649`).

B6 (Must). Project offers "Add a folder" (the existing folder browser on a chosen machine) and, if the scan found
Claude or Codex sessions in folders that are not projects yet, "Import N projects" with a checklist. Import reuses
wave 2's import and is resend-safe.
Source: T3's Projects step imports with stable ids (`WelcomeWizard.tsx:1173-1522,1299-1347`). Zeron has none.

B7 (Must). Done shows a summary card: Look ("Dark · Nord"), Machines ("VPS, Mac (asleep)"), Agents ("Claude,
Codex on VPS; Claude on Mac"), Project ("markhor" or "None yet"). With a project: "Start a chat" opens a new chat in
it. Without: "Add a project" plus a quiet "I'll do this later".
Source: Zeron Done (`onboarding.rs:1196-1321`): "You're all set", summary rows, "Start using Zeron" or "Add a
project" with "I'll do this later".

B8 (Must). When it shows: after the auth gate, on a device that has not finished it, and only if the servers it
reaches have no chats yet. A device that meets an existing server with chats marks onboarding done silently.
Source: T3 shows the wizard only for a fresh workspace and records completion otherwise
(`t3code/apps/web/src/onboarding/firstRun.logic.ts:78-147`; `t3code/apps/web/src/components/onboarding/FirstRunGate.tsx:143-148`). Zeron decides by a
missing settings file (`comet/crates/ui/src/settings.rs:2185-2192`).

B9 (Must). State per device: the current step and done flag are saved on every step change, so a reload or quit
resumes at that step with earlier choices applied. "Run setup again" in Settings starts it from Welcome at any time.
Source: Zeron restarts at Welcome after a quit and can re-run only with `ZERON_ONBOARDING=<step>`
(`comet/crates/ui/src/shell.rs:2570-2577`). T3 saves nothing until finish (`t3code/apps/web/src/onboarding/firstRun.ts:3-7`) but re-runs at `/welcome`.

B10 (Must). Phone first run (narrow screen, touch): Welcome, Look, Notifications (the existing push toggle and its
iPhone Home Screen hint), Done. Machines and agents are shown read-only in Done; fixing them waits for a keyboard.

B11 (Should). On desktop, a Notifications step between Project and Done when the browser supports it.

B12 (Later). A "what's new" step after big updates; a short shortcuts tour.

## Markhor today
- The only first-run screen is the auth gate: "Connect to Markhor", "Open the link `markhor serve` printed, or paste
  the token from it here." (`apps/web/src/auth/token-screen.tsx:18-46`). Pair links use `#pair=` once
  (`apps/web/src/auth/pair-claim.ts:7-16`). The installer prints a link (`deploy/macos/install.sh:181-186`).
- No onboarding code (grep of `apps/web/src` and the desktop shell for onboard, welcome, first run: nothing).
- Pieces to reuse: the theme picker in sidebar settings (`apps/web/src/conversations/sidebar-settings.tsx`), the
  folder browser and new-project dialog (`apps/web/src/projects/`), the import dialog (`apps/web/src/import/`), the
  push toggle (`apps/web/src/push/push-toggle.tsx`), hub peers (`apps/web/src/environments/use-hub-peers.ts`), and the
  agent list from `/v1/environment` (`crates/contract/src/reply.rs:113-121`).

## Edge cases
- Server unreachable mid-flow: the step shows "Can't reach <machine>" with Retry; Back and Skip still work.
- Hub peer asleep: listed as "Asleep" with no scan; Done says "(asleep)". Never blocks.
- Two devices onboarding at once: choices are per device; projects and imports are server-side and resend-safe.
- The desktop app: its connect flow picks the server first (`apps/desktop/src-tauri/src/shell/connect-flow.rs`), then
  the web flow runs inside it.
- No agent anywhere: the user can still finish; the composer later says why a send can't run.
- Agent quirks: OpenCode's default model is refused upstream and pi may report a bad key on this Mac
  ([how-to-work](../handoff/2026-10-25-how-to-work.md), gotchas). Onboarding shows wave 5's exact status line, not a
  guess.

## Performance budget (S57, flow part)
| What | Target | How measured |
| --- | --- | --- |
| Scan of 2 machines, 4 agents each, cold | ≤ 2 s to all rows (wave 5 S45 per probe) | S57 with fake CLIs |
| Cost after done | 0: the onboarding chunk is never loaded again | bundle and network log |

## Their bugs to avoid
- Zeron: no reason on a greyed Continue (`onboarding.rs:642-652`); stuck on "Looking" with no Skip
  (`onboarding.rs:1351-1365`); "ready" ignores sign-in (`onboarding.rs:133-150`); restart from Welcome after quit.
- Zeron's `awaiting_sign_in` is never cleared after a failed or cancelled sign-in, so a later sign-in jumps the flow
  (`onboarding.rs:211-215,297-300`). Lesson: no hidden flags; each step reads current state.
- T3 swallows Escape entirely and has only a telemetry notice (`WelcomeWizard.tsx:221-225,433-445`). Markhor sends no
  telemetry, so there is nothing to consent to.

## Left out on purpose
Zeron's cloud sign-in, workspace creation, GitHub device code and wallpaper (`onboarding.rs:916-1109`). T3's T3
Connect and pairing form. Installing agents from Markhor.

## Hard constraints
- No change to auth, pairing or tokens. The gate stays first. No telemetry.
- Running an agent's login is wave 5's B8 and needs Zain's OK there.
- Files named `onboarding-*`, components under 200 lines. No new server state except reuse of existing routes.

## Acceptance checklist
- [ ] A fresh server and device show the flow; a server with chats skips it (B8).
- [ ] Agents is filled on arrival; Skip is there from the first frame; Continue explains itself (B2, B3).
- [ ] A signed-out agent is not counted ready; Sign in opens the terminal (B3, B4).
- [ ] Reload on step 3 resumes on step 3; "Run setup again" works (B9).
- [ ] Phone flow is four steps (B10). Done's summary matches reality (B7).

## Not verified
- How long wave 5's probes take on the VPS over the hub; the 2 s target is borrowed from S45.
- Whether imported projects from both agents de-duplicate by folder.
