# Wave 2: Import existing sessions

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @999cb85.

## Goal
Let a user pick a Claude Code or Codex session that was started in a terminal, see it as a Markhor chat, and keep going in it. The terminal and Markhor must not corrupt each other, and nothing the agent wrote is ever modified.

## Behaviours

**B1 (Must). List by project folder.** In a project, an "Import session" action lists the agent's own sessions whose recorded folder equals the project folder (after resolving symlinks). Sources: Claude Code, Codex. Newest first, paged. A session can also be picked by its id.
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:914,919 (`~/.claude/projects`), :971 (`sessions`); t3code/packages/contracts/src/agentSessions.ts:5 (sources are `claudeAgent`, `codex`); pingdotgg/t3code#330 (pick from a list or by thread id); pingdotgg/t3code#17697 (same folder through a symlink became two projects). Zeron: not found in code (comet/crates/engine/src/local_import.rs:1-23 imports Zeron's own profile, not terminal sessions). Markhor: crates/adapter-claude/src/transcript.rs:82-99 already walks `projects/*/<id>.jsonl`.

**B2 (Must). One row per session.** Each row shows: title, first-prompt preview (one line), last activity time, message count if cheap, agent, size, and a badge if already in Markhor or open in a terminal. Title order: the agent's own custom or AI title, else the first user prompt (first line, 100 characters, Codex preamble blocks skipped), else "Imported session". Sidechain, meta and compact-summary records never set the title.
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:247,270-273,285-287,493.

**B3 (Must). Never scan everything.** Listing reads only the head of each file (cheap metadata), caps files per source, and never reads a whole large file. Listing the first page must not wait for a full scan.
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:44-54 (prefix bytes, per-source caps 5000 files and 64 MiB).

**B4 (Must). Transcript is a tail, not a full replay.** The imported chat shows the last 200 messages (user and assistant text) plus the first user message, with a visible line at the top: "Earlier history stays in the agent's own session. N messages not shown." Tool calls and thinking from before the import are not rebuilt. After import the chat behaves like any Markhor chat. "Show full history" is Later.
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:58,487 (200 messages, first message kept). Markhor: crates/adapter-codex/src/wire.rs:144 can read a thread with every item; crates/adapter-claude/src/transcript.rs:12 caps reads at 50 MiB.

**B5 (Must). Continue means resume the native id.** Import records the agent's own session id. The first message in Markhor resumes that id (Claude `--resume <id>`, Codex `thread/resume <id>`). Markhor never makes a new id for it and never copies the history into a second session.
Source: crates/server/src/queue/queue-claim.rs:87-88 (resume is true when a session id is already stored); crates/adapter-claude/src/launch.rs:77-84; crates/adapter-codex/src/wire.rs:106-116. Bug to avoid: pingdotgg/t3code#15243.

**B6 (Must). Terminal still open.** Before the first send, and before each send, Markhor checks whether the session file changed in the last N seconds or a process holds it. If so, show: "This session looks active in a terminal. Sending from here can interleave with it." The user may continue anyway. The check is advice, not a lock. Markhor never kills the terminal's process.
Source: Markhor. T3 and Zeron: not found in code.

**B7 (Must). Terminal gets the new turns.** Because Markhor resumes the same native session, turns made in Markhor are written by the agent into its own file. Running `claude --resume <id>` or `codex resume <id>` in a terminal later shows them. Markhor adds no sidecar state the terminal needs.
Source: Markhor; follows from B5.

**B8 (Must). No duplicates.** Importing a session already imported (same agent and native id) opens the existing chat. It never creates a second one. The list marks it "In Markhor".
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:1385 and t3code/apps/server/src/project/AgentSessionImporter.ts:229 (`AlreadyImported`).

**B9 (Must). Import is idempotent and crash safe.** The import is one server write (chat row, tail messages, native id). A retry with the same request key returns the same chat. A crash leaves either nothing or a whole chat.
Source: crates/server/src/conversation/conversation-create.rs:55-59 (`replay` on create). T3: importer checks "non-imported activity" (t3code/apps/server/src/project/AgentSessionImporter.ts:80).

**B10 (Must). Read only.** Markhor opens agent files read-only and never writes, renames or deletes them. Credentials and auth files in the agent folders are never opened.
Source: crates/adapter-claude/src/transcript.rs:109 (`read-only: never open for writing`); AGENTS.md Safety.

**B11 (Must). Bad files fail alone.** An unreadable, partly written or unknown-format file shows as a greyed row with a reason. It never breaks the list. A line that does not parse is skipped. A file with no usable user message is not listed.
Source: t3code/apps/server/src/project/AgentSessionScanner.ts:294-296 (returns null past the record cap); crates/adapter-claude/src/history.rs (`parse_entry`).

**B12 (Should). Host is the machine that owns the files.** The list and the import run on the Markhor server that will run the agent. On a VPS server, only the VPS's sessions are listed. The UI says which host it is listing. Moving a session between hosts is Later.
Source: Markhor (docs/mac.md, docs/vps.md); pingdotgg/t3code#5363 (open request to move a session between machines).

**B13 (Should). Folder does not match a project.** Sessions from folders with no Markhor project appear under "Other folders" with an "Add project and import" action.
Source: Markhor. t3code issue pingdotgg/t3code#10961 (import only reachable in onboarding) shows the cost of hiding it; entry point must stay in the project menu.

**B14 (Later). OpenCode and Pi.** List and resume them if their CLI exposes a stable session list. Not required for wave 2.
Source: crates/adapter-opencode, crates/adapter-pi exist; no list or history reader found.

## Markhor today
- Chats are always born in Markhor. `create_conversation` makes a fresh v7 uuid as the native id (crates/server/src/conversation/conversation-create.rs:98).
- Resume already works: a stored `resume_session_id` turns the next run into a resume (crates/server/src/queue/queue-claim.rs:87-88; column in store-migrate.rs:20).
- Claude's history is read only for crash recovery, tail capped at 50 MiB (crates/adapter-claude/src/transcript.rs:12,109-127). Codex reads a thread over its app server (crates/adapter-codex/src/reconcile.rs:49, crates/adapter-codex/src/wire.rs:144).
- Codex rejects a resumed id that is not a UUID (crates/adapter-codex/src/launch.rs:75). Claude requires a UUID too (crates/adapter-claude/src/launch.rs:31).
- Missing: session listing, metadata reader, import write, terminal-activity check, "In Markhor" marks, any web UI. `apps/web/src/projects` has no import action.

## Edge cases
| Case | Must happen |
|---|---|
| Offline (browser) | List and import need the server. Show "can't reach server"; no half chat. The import button is disabled while offline. |
| Server offline | Imported chats still open from the server's journal. Nothing depends on the agent files after import except the next resume. |
| Server crash mid import | B9: no chat or a whole chat. Retry returns the same chat. |
| Browser reload mid import | Request key is stable; reload shows the new chat once or the list again. |
| Phone | List is one column, rows tap-sized, preview one line. Import is one tap plus confirm. Terminal-active warning is readable without scrolling. |
| Two devices, same session | Both see "In Markhor" after the first import. A second tap opens the existing chat (B8). |
| 100 MB jsonl | Listing reads the head only. Import reads at most the tail window (B3, B4). Import finishes in the time budget below; the chat says how much was skipped. |
| Terminal open at the same time | B6 warning. If the user continues, both writers append to one file. Markhor does not claim this is safe. |
| Session file missing on resume | The send fails with "the agent's session file is gone" and keeps the chat read-only. No silent new session. Matches the `unknown` verdict at `crates/adapter-claude/src/transcript.rs:41`. |
| Format change between CLI versions | Unknown record types are skipped (B11). If title or ids cannot be found, the row is greyed. Tests use one fixture per supported CLI version. |
| Session from another folder after a move | Folder from the file is the source of truth. If the folder no longer exists, row is greyed: "folder missing". |
| Re-import after the terminal added turns | B8 opens the chat. Newer terminal turns are not backfilled in wave 2 (Later). Say so in the chat header. |
| Huge single line (image base64) | Line is skipped for preview; message text is cut at 64 KiB (as verdict.rs:7). |

## Performance budget
| What | Target | How measured |
|---|---|---|
| First page of 50 rows with 5000 sessions on disk | ≤ 300 ms server, ≤ 100 ms to paint after reply | New S15 gate: fixture tree of 5000 small jsonl files, time `list` and paint |
| List on a 100 MB file among them | no extra time over a small file (head read ≤ 32 KiB per file) | S15 gate with one 100 MB fixture, compare to small |
| Import a 100 MB session | ≤ 1.5 s, server RSS grows ≤ 64 MiB | S15 gate; RSS sampled as in S3 |
| First paint of the imported chat | Same as S6: ≤ 400 ms with snapshot | Existing S6 cold open on the imported chat |
| Warm switch to imported chat | S1 and S7 unchanged (≤ 100 ms and ≤ 16 ms p95) | Existing S1, S7 |
| Server RSS while listing | ≤ 250 MiB (S3 cap) | Existing S3 sampler during S15 |

## Their bugs to avoid
- pingdotgg/t3code#15243 (open): imported Claude threads failed on the first follow-up with "Session ID already in use", because the adapter passed `--session-id` instead of `--resume`. Lesson: B5 needs a test that sends a first message after import for both agents.
- pingdotgg/t3code#10961 (open): import was reachable only in onboarding. Lesson: B1 lives in the project menu.
- pingdotgg/t3code#17697: symlinked folder made two projects, splitting threads. Lesson: compare real paths in B1.
- t3code/apps/server/src/project/AgentSessionScanner.ts:57-62: a 4 GiB per-transcript allowance and 100k records. Lesson: Markhor caps tighter (B3, B4).
- t3code/apps/server/src/project/AgentSessionImporter.ts writes the thread with no conversation head. Lesson: record "resume first" state explicitly (B5).
- Zeron: no terminal-session import found; its only import is profile migration (comet/crates/engine/src/local_import.rs:1-23). Nothing to copy. comet issues were not searchable (repo not accessible via gh).

## Hard constraints
- Native Claude Code and Codex only. Resume uses their own session ids, login, billing and permissions (AGENTS.md Safety).
- Agent files are read-only to Markhor. Credentials are never read or copied.
- Server owns the import; the browser only asks (ENGINEERING.md rule on durability).
- Imported session id must be a UUID for both agents (launch.rs checks above).
- No new dependency; each new Rust or web file stays under 200 lines.

## Acceptance checklist
- [ ] A project shows only sessions whose folder equals the project folder, symlinks resolved (B1).
- [ ] Row shows title, one-line preview, time, agent, "In Markhor" and "Open in terminal" badges (B2).
- [ ] Listing with 5000 files and one 100 MB file meets S15 numbers (B3).
- [ ] Imported chat shows last 200 messages and the "N messages not shown" line (B4).
- [ ] First message after import resumes the same native id for Claude and for Codex; no new id appears (B5).
- [ ] `claude --resume <id>` in a terminal shows the Markhor turns afterward (B7).
- [ ] Terminal-active warning shows, can be dismissed, and kills nothing (B6).
- [ ] Importing the same session twice, from two devices, gives one chat (B8).
- [ ] Killing the server mid import leaves no half chat; retry works (B9).
- [ ] No write, rename or delete happens in `~/.claude` or `~/.codex` (check with a read-only mount test) (B10).
- [ ] A corrupt file and an unknown-format file show greyed rows and the list still loads (B11).
- [ ] Rows state which host they came from (B12).
- [ ] Phone layout is usable at 375 px width (Edge cases).

## Not verified
- Exact Codex rollout file location and field names under `~/.codex/sessions` on the current CLI. Markhor reads Codex over its app server, not the files. A list may need the app server's thread list; not confirmed in Markhor code.
- Whether Claude Code and Codex tolerate two writers on one session; the "in use" error in pingdotgg/t3code#15243 suggests Claude refuses a second `--session-id`, not a second `--resume`.
- How to detect a live terminal reliably (file mtime vs process check). Not found in either reference.
- OpenCode and Pi session storage: not investigated.
- comet issues (repo not reachable by gh). A later t3code search hit the GitHub rate limit, so issue coverage is partial.
- Real session file contents were not opened; only directory names.
