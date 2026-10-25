# Problems log

Known problems and gaps, newest first. A later review pass keeps this current: add what it finds, and close entries
with the date, the fix and its evidence. An entry without evidence stays open.

| Opened | Problem | Status |
|---|---|---|
| 2026-10-25 | Zenro starts Codex in its read-only sandbox, so every file write by Codex asks for approval (pilot rounds 1–2: Codex changed no files once denied). Product choice for Zain: default Codex chats to `workspace-write` (writes inside the chat's folder sandboxed, like Codex's own default) or keep asking. | open |
| 2026-10-25 | S8 bench gate failed once on the redesign (1 of 241 painted frames 8 px off the bottom) while three builders compiled on the same Mac; rerun when quiet. | open |
| 2026-10-25 | pi adapter not yet run against a real pi: the guard extension loading (`--extension`, `import type`), `get_commands` listing it, `--session-id` resume, `agent_settled`/`abort` order and real usage numbers are only proven against the fake. Gaps in `crates/adapter-pi/PROTOCOL.md`. | open |
| 2026-10-25 | The same lock flake hit `approval-restart::an_in_process_crash_expires_the_pending_approval_at_boot` once (start_server failed on restart); it passed 3 times alone and in the next full run. | open |
| 2026-10-25 | Models and limits (`docs/contract/usage-routes.md`): Claude `rate_limit_event` with utilization and Codex `account/rateLimits/updated` are fixture-tested only, not seen live; the Zenro routes were not run against real agents; Claude's `availableModels` setting is not applied (static list plus env only). | open |
| 2026-10-25 | A failed model-list probe has no back-off: after a failure each `GET /v1/models` spawns `codex app-server` again (up to 5 s). | open |
| 2026-10-25 | Codex's own sandbox failed on the VPS (Ubuntu restricts unprivileged user namespaces), so Codex couldn't run shell commands without an approval to run unsandboxed; the first pilot's Codex arms changed no files. | **closed** 2026-10-25: AppArmor profile `/etc/apparmor.d/codex-bwrap` grants `userns` to Codex's bundled bwrap only; the bwrap test that failed now prints "sandbox OK". Breaks if a Codex update moves that binary. |
| 2026-10-25 | The `gh` login on the VPS is stored in plain text (`~/.config/gh/hosts.yml`, no keyring), readable by agents running as the same user; same root cause as the Zenro token entry. | open |
| 2026-10-25 | Security: agents run as the same OS user as Zenro, so an agent can read `~/.zenro/token` and call Zenro's API, including deciding its own approvals. Fix options: deny agents read access to Zenro's data dir in each agent's permissions (partial), or run agents under a separate OS user (real fix). Found by Codex review of the phase 5 spec. | open |
| 2026-10-25 | Sub-agent usage: Codex child threads and OpenCode child sessions are not counted (marked `children_unknown`); Claude background sub-agents still running when `-p` exits are stated nowhere. | open |
| 2026-10-25 | `Usage.input_tokens` means different things per adapter: Codex includes cache reads, Claude excludes them (OpenCode unverified); 5-minute and 1-hour cache writes are merged though priced differently. Cost totals across agents are not comparable until normalised. | closed 2026-10-25: `Usage` now carries scope, completeness, a per-run delta and the agent's running total (Claude `model_usage_since_last_result` / `modelUsage`, Codex `tokenUsage.total`, OpenCode steps and `session.usage.*`); goldens in each adapter's `tests/*/turn.rs`, server checkpoints in `usage-checkpoints.rs`, v9 migration in `store-migration-v8.rs`. Still unverified live: whether Codex `cacheWriteInputTokens` sits inside `inputTokens`. |
| 2026-10-25 | Two test files break the 200-line rule: `crates/adapter-claude/tests/claude/question.rs` (229) and `crates/adapter-codex/tests/codex/question.rs` (209). | open |
| 2026-10-25 | VPS has no git identity (`user.email`), so creating a project or publishing there fails with `git_failed` until it is set; `gh` is not installed on the VPS either. | **closed** 2026-10-25: Zain installed and logged in `gh` (scopes repo, read:org, workflow, gist) and set the global git identity; verified with `gh auth status` and `git config --global user.email`. |
| 2026-10-25 | Reference folders: agents' shell commands (Bash) can still write into them; only edit tools are blocked. | open |
| 2026-10-25 | Codex: a reference folder inside the project stays writable by Codex's own workspace sandbox; user `writable_roots` or full access still apply. | open |
| 2026-10-25 | OpenCode: a symlink inside the project pointing into a reference gets past the rules (OpenCode doesn't resolve symlinks). | open |
| 2026-10-25 | Reference folder rules for Claude (`--settings` deny) and OpenCode (session permissions) verified against the binaries only, not live. | **closed** 2026-10-25: live check on the VPS and the Mac; all three agents read the reference, wrote in the worktree, and were denied writing into the reference (Claude "denied by your permission settings", Codex "Denied in Zenro", OpenCode "Permission denied: edit"). |
| 2026-10-25 | A rare test failure (1 run in ~10) in the workspace suite: `question-restart::an_in_process_crash_expires_the_pending_question_at_boot` saw "another zenro server already owns the data folder" (data-folder lock not released before the restart in time). | open |
| 2026-10-25 | VPS service wrote the pairing link with its token to journald (stdout). | **closed** 2026-10-25: `StandardOutput=null` in `deploy/linux/zenro.service`; installer rerun on the box 2026-10-25 (verified in the unit file); older journal lines still hold the old token until they rotate, or rotate the token. |
| 2026-10-25 | The Mac has no daily backup job like the VPS timer. | open |
| 2026-10-25 | On the Mac, launchd may not stop an agent that detaches from Zenro's process group; systemd's `KillMode=control-group` covers this on the VPS. | open |
| 2026-10-25 | Mac launchd: start at login and wake after sleep untested (installed and running for real since 2026-10-25). | open |
| 2026-10-24 | Reconnecting notice has no retry countdown; the client doesn't know the retry time. | open |
| 2026-10-24 | No unread state, so the sidebar has no unread dot. | open |
| 2026-10-24 | Composer footer shows the model only after a run starts in that tab; no environment name. | open |
| 2026-10-24 | No "Worked for" timer after a reload: stored blocks carry no timestamps. | open |
| 2026-10-24 | Half-written Markdown can still shift the stream by up to 26 px once or twice per reply. | **closed** 2026-10-25: Markdown mend in the worker plus tail fixes (`markdown-mend*.ts`, `markdown-tail*.ts`); `pnpm bench:shrink` went from 3–8 shrink frames per run (worst 26 px) to 0 in all 13 runs. |
| 2026-10-24 | ⌘N is usually taken by Chrome and Safari for a new window. | open |
