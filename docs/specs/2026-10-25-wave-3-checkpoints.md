# Wave 3: Checkpoints (file snapshots per turn)

2026-10-25. Behaviour spec. Sources: T3 Code @e9d61252, Zeron @4443e6b, Markhor main @18460f7.

## Goal
Before and after every agent turn, Markhor saves what the chat's folder looked like, outside the user's repo. That lets files go back to "before turn N" and lets each turn show what it changed. This is the base for [rewind and fork](2026-10-25-wave-3-rewind-fork.md), [retry and edit](2026-10-25-wave-3-message-actions.md) and [per-turn diffs](2026-10-25-wave-3-turn-diffs.md). It has no UI of its own beyond a status.

## Behaviours

B1 (Must). A snapshot is taken at turn start, after the queue claims the message and before the agent gets the prompt, and at turn end for every outcome (done, failed, stopped, unknown). A steer inside a turn does not take a new start snapshot.
Source: T3 baseline at turn start (`t3code/apps/server/src/orchestration-v2/RunExecutionService.ts:924-939`) and end capture (`CheckpointCaptureService.ts:57-278`). Zeron only snapshots at start and re-snapshots on a steer, which resets the base mid-turn (`comet/crates/engine/src/diff_sync.rs:455-489`, `comet/crates/engine/src/sessions.rs:1294-1297`). Markhor hook points: after `record_sent_text` and before `start_turn` (`crates/server/src/dispatch/dispatch-run.rs:89-113`); after `pump_events` and before `finish` (`dispatch-run.rs:131-147`).

B2 (Must). Snapshots live in a git store of Markhor's own under the data dir. It reads the checkout's objects as an alternate. Markhor never writes to the checkout's `.git/objects`, refs, index, config or hooks.
Source: Zeron moved to a private object dir after one checkout collected ~20 GB of loose objects and git ran 23 `pack-objects` at once (`comet/crates/engine/src/diff_sync/turn_snapshot.rs:1-27`). T3 still writes blobs into the user's repo and keeps hidden refs there (`t3code/apps/server/src/vcs/GitVcsDriver.ts:819-1159`; refs at `t3code/apps/server/src/orchestration-v2/CheckpointService.ts:26,161-172`).

B3 (Must). The snapshot index is kept per chat between snapshots, so a snapshot only re-hashes files whose stat info changed. A fresh index every time is what makes T3 slow on big repos.
Source: T3 comment "Temporary-index git add scales poorly (50k files took ~30 s)" (`t3code/apps/server/src/vcs/GitVcsDriverCore.ts:74-75`). Zeron layers each snapshot on the last one (`comet/crates/engine/src/diff_sync.rs:1998-2070`).

B4 (Must). What is saved: tracked files plus untracked files that are not ignored. Ignored files (node_modules, build output) are never saved. Untracked files over 8 MiB, and untracked content past 10,000 files or 256 MiB, are skipped. Skipped paths are recorded so rewind can say what it cannot restore. `.markhor-worktrees` is always excluded.
Source: Zeron bounds (`turn_snapshot.rs:44-60`). Markhor's diff already excludes `.markhor-worktrees` (`crates/server/src/git/git-diff.rs:143-157`).

B5 (Must). Deadlines: the start snapshot gets 2 s. Past that the turn starts anyway and the checkpoint is "missing". The end snapshot gets 30 s. A checkpoint never blocks a turn longer than 2 s.
Source: Zeron uses a 120 s backstop (`turn_snapshot.rs:53-55`), which is fine for a diff but too long in front of a turn.

B6 (Must). Each checkpoint stores, in the database: run id, start or end, tree id, HEAD commit at that moment, status (`ready`, `partial`, `missing`, `error`), skipped count, and for end checkpoints a file summary against the turn's start (path, added/modified/deleted/renamed, +/− lines). A `checkpoint.captured` journal event tells every device. The rows are small; trees stay in the store.
Source: T3 shape (`t3code/packages/contracts/src/orchestrationV2.ts:1236-1261`; status enum `:1253`). T3 quirk: `files[].kind` is always "modified" (`CheckpointService.ts:477`). Markhor needs a new DDL after v20 (`crates/server/src/store/store-schema.rs:1`, migrate chain `crates/server/src/store/store-migrate.rs:129-150`).

B7 (Must). Restore to "before turn N" touches only the paths that turns N to the latest changed (the union of their start-to-end summaries). Each path gets its content from the start of turn N, or is deleted if it did not exist then. Every other file is left alone.
Source: T3 restores the whole tree with `git restore --source … -- .` plus `git clean -fd` (`GitVcsDriver.ts:1161-1247`), and its docs warn "That also undoes edits you made yourself" (`t3code/docs/user/composer.md:152-153`).

B8 (Must). Before restoring, the user sees the file list (a dry run). A file whose current content differs from the last end checkpoint is marked "changed since the agent's last turn (by you or another chat)". Any file can be unticked.
Source: Claude's native `rewind_files` request has a `dry_run` that returns stats first (Claude Code 2.1.310 binary strings; see the rewind spec). Neither T3 nor Zeron previews.

B9 (Must). Right before a restore, Markhor takes a safety snapshot. "Undo rewind" puts those files back. It is offered until the next turn starts in that chat.
Source: Markhor. T3's rollback "cannot be undone" (`t3code/apps/web/src/components/chat/useTimelineRewind.ts:178-227`).

B10 (Must). A restore is refused while any run is active in any chat whose folder is the same as, inside, or above this chat's folder. The message names that chat. Markhor's one-run rule is per chat (`one_active_run`, `store-schema.rs:80-81`), but folders can be shared.
Source: T3 allows restore only for isolated worktrees and checks every thread, O(threads) (`t3code/apps/server/src/orchestration-v2/CheckpointRestoreSafety.ts:13-94`). Markhor restores fewer files (B7), so a running-run check is enough.

B11 (Must). Restore changes file contents only. It never moves HEAD, rewrites commits, changes the index or deletes branches. If a rewound turn made a commit, the commit stays and the restored files show as changes against it.
Source: Markhor rule (AGENTS.md: preserve the user's native state). T3 runs `git reset` as part of restore (`GitVcsDriver.ts:1161-1247`).

B12 (Must). Retention: each project store has a size cap (proposal 1 GiB) and each chat keeps its last 200 turns. The oldest checkpoints go first. A dropped one shows "Files for this turn are no longer kept". Conversation rewind still works. Deleting a chat drops its checkpoints. Archiving keeps them. Store cleanup runs when no turn is running in that folder, at most once a day, and only inside the store.
Source: T3 never prunes refs except on rollback (`CheckpointRollbackService.ts:277-279`). Zeron sweeps stale stores at boot (`turn_snapshot.rs:230-252`).

B13 (Must). Projectless chats and folders that are not git repos get no checkpoints in wave 3. The rewind dialog says "Files can't be restored here: not a git folder", and conversation rewind still works.
Source: T3 stores `missing` for non-git folders (`CheckpointService.ts:385-399`).

B14 (Should). Before restoring a path, Markhor checks that its objects still exist. A `git gc` in the checkout can prune blobs that a checkpoint reads through the alternate. Missing ones are listed as "no longer available", and partial restores are never written silently.
Source: Zeron notes the same alternate quirk (`turn_snapshot.rs:19-22`).

B15 (Should). The end-of-turn row shows a quiet marker: "Files saved", or "Files not saved: too big", "timed out" or "not a git folder".

B16 (Later). Snapshots of plain (non-git) folders. Restore one file to any turn ("put this file back to turn 3"). Fork into a new worktree seeded from a checkpoint.

## Agent support
Snapshots are agent-agnostic: Claude, Codex, OpenCode and pi all get the same files behaviour. We deliberately skip the native file restores. Claude's needs `CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING=true` on every spawn, works only for turns recorded after that, and is reached through a hidden flag. OpenCode's is `revert/stage {files:true}`, and T3 deliberately passes `files:false` and keeps its own git checkpoints (`t3code/packages/provider-opencode/src/server/v2/adapter.ts:2877-2888`). Codex and pi have no file restore at all. Details are in the [rewind spec](2026-10-25-wave-3-rewind-fork.md#agent-support).

## Markhor today
- No snapshots, no checkpoint table, no rewind (grep found nothing in `crates/server/src`, `crates/contract/src`).
- A run id is minted at claim (`crates/server/src/dispatch/dispatch-scheduler.rs:66`). Every outcome goes through `finish` (`dispatch-run.rs:186-198`) except boot recovery, which ends runs without it (`crates/server/src/run/run-boot.rs:20`).
- Git runner: no shell, prompts off, process-group kill on timeout, 10 s read step (`crates/server/src/git/git-command.rs:11-13,61-78,99-123`).
- Backups copy the SQLite database (`crates/server/src/store/store-backup.rs:15-25`). The store must stay out of backups by design.

## Edge cases
- Crash mid-snapshot: a temp index or half-written objects are swept at boot. The checkpoint is "missing", never "ready".
- Crash mid-restore: a restore is a durable operation row (started, files done, done). At boot, a started restore is put back from the safety snapshot and the chat shows "Rewind interrupted; files put back as they were".
- Crash during a turn: there is no end checkpoint. The next turn's start snapshot stands in, labelled.
- Two devices: checkpoints are server-side. Both see the same status through the journal.
- VPS vs Mac: same behaviour. The VPS disk cap is its own setting. The Mac's laptop sleep pauses nothing (there are no timers).
- Large repos: 100k tracked files. The first snapshot fills the index (cold). Later ones only hash changed files. If the first one passes 2 s it is skipped, and the index keeps filling in the background for the next turn.
- Submodules are saved as their commit pointer, not their contents. LFS files are saved as pointer files. Symlinks are saved as links and never followed. On macOS, case-only renames show as rename.
- A removed worktree folder: restore is refused ("this chat's folder is gone"). Markhor does not re-create worktrees (T3 does, `CheckpointRollbackService.ts:202-219`).
- The user edits files between turns. Those edits are inside the next turn's start snapshot, so "before turn N" includes them.

## Performance budget (S19)
| What | Target | How measured |
| --- | --- | --- |
| Start snapshot added before the agent gets the prompt, 10k-file repo, 5 files changed | p95 ≤ 150 ms | S19: bench repo, fake adapter, time from claim to `start_turn` |
| Same, 100k-file repo (the S12 repo) | p95 ≤ 600 ms; cold first ≤ 2 s or skipped | S19 |
| End snapshot to `run.ended` journaled | p95 ≤ 300 ms (10k files) | S19 |
| Store growth, 100 turns each editing 5 files of 20 KiB | ≤ 15 MiB | `du` of the store |
| Checkout `.git` growth from checkpoints | 0 bytes (hard fail) | `du` of `.git` before and after |
| Server RSS during a snapshot | +≤ 32 MiB | process RSS sample |
| Idle cost | 0: no watcher, no timer | S6 idle unchanged |

## Their bugs to avoid
- Zeron's 20 GB of loose objects in the user's repo (`turn_snapshot.rs:1-17`). Lesson: B2, with a hard 0-byte gate.
- T3's `git clean -fd` deletes the user's untracked files on restore. Lesson: B7 and B8.
- T3 has two ref schemes (v1 and v2, `t3code/apps/server/src/checkpointing/Utils.ts:4-9`) and no ref GC. Lesson: one store and B12.
- Zeron keeps snapshots in memory, so "Latest turn" is gone after a restart (`comet/crates/engine/src/diff_sync.rs:157-161,189-190`). Lesson: rows in SQLite, trees in a store on disk.

## Left out on purpose
T3's sparse-checkout handling (~100 lines), nested-repo recovery, the "git import" filter for pulls, the worktree isolation scan of every thread, fsync and Windows flags, and worktree re-creation (`GitVcsDriver.ts:803-1062`, `CheckpointRestoreSafety.ts`). Zeron's watcher and repair loops (`diff_sync.rs:73-85`). These came from T3's 5,000 lines and Zeron's 1,069-line store. Markhor restores fewer files, so it needs fewer guards.

## Hard constraints
- The only writes in the user's repo are the restored file contents (B7) after an explicit confirm.
- Contract changes (checkpoint event, status on blocks) go through the integrator (`AGENTS.md`). A new DDL file follows the existing per-feature pattern.
- Git work runs outside `store.write` closures. Only small rows are written to the database.
- Files under 200 lines, named `checkpoint-*`.

## Acceptance checklist
- [ ] Start and end checkpoints exist for done, failed, stopped and unknown runs (B1).
- [ ] The checkout's `.git` is byte-identical after 100 turns (B2, S19).
- [ ] The second snapshot on a 100k-file repo hashes only changed files (B3, S19).
- [ ] An 8 MiB+ untracked file and an ignored folder are skipped and listed (B4).
- [ ] A 3 s snapshot does not delay the turn past 2 s; the checkpoint is "missing" (B5).
- [ ] Restore changes only files the rewound turns touched; an untracked file of the user's survives (B7).
- [ ] The dry run marks files changed outside the chat; unticked files stay (B8).
- [ ] Undo rewind restores the pre-rewind files (B9).
- [ ] Restore is refused while a run is active in a chat sharing the folder (B10).
- [ ] HEAD, the index and branches are unchanged after a restore (B11).
- [ ] The size cap drops the oldest checkpoints first; the dropped status is shown (B12).
- [ ] Non-git and projectless chats say why files can't be restored (B13).
- [ ] Kill -9 during a restore puts files back at boot (Edge cases).

## Not verified
- The S19 targets are proposals. The stat-cached index speed-up is taken from Zeron's design, not measured on Markhor.
- That alternates plus a private store work with every git version Markhor supports. That `git gc` in the checkout prunes blobs a checkpoint still needs only after the normal 2-week grace.
- GitHub issues for T3 and Zeron were not searched (no network). The lessons come from code comments.
