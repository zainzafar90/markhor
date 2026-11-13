# Phase 4 routes (workspaces)

The contract for the phase 4 server and web work. Types live in `crates/contract/src/{project,worktree,browse,git,write}.rs`
and `apps/web/src/contract/*-contract.ts`; every shape here has a golden fixture in `crates/contract/fixtures/`.
Spec: `DOMAIN.md`, "Projects, workspaces and worktrees".

## Rules for every route

- All routes sit under `/v1`, need the existing auth, and reply with `ErrorReply` on failure (status from
  `ErrorCode::http_status`). Bodies use `deny_unknown_fields`; optional fields may be omitted or `null`.
- **Home** is the server process's `$HOME`, canonicalized. **Projects root** is `<home>/projects` unless configured.
- **Paths.** Every folder path in a body or reply is absolute, except browse's `path` (relative to home). The server
  canonicalizes (resolves symlinks) and refuses anything outside home with `path_outside_home`. A missing folder, or a
  file where a folder is needed, is `path_not_found`.
- **Folder names** (new project, clone): `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, else `invalid`. Display names (open,
  update): 1 to 100 chars, no control chars.
- **Cursors** are opaque strings; a bad one is `invalid`. `limit` above the max is `invalid`, not clamped.
- **Ids** are client-made UUIDv7s, as for conversations: same id and same body replays (`200`, `replayed: true`,
  no event); same id, different body is `project_id_conflict`.
- **Git and gh** run with explicit timeouts (diff steps 10 s, publish and clone steps 120 s / 10 min). A timeout is
  `git_timeout` (504, outcome unknown); any other failure is `git_failed` (502). Messages never carry credentials.
- Markhor stores no diff, PR body or file content. The PR's URL and number are the only PR facts kept.

## Projects

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `GET /projects?q=&cursor=&limit=` | none | `ProjectList` (200) | `invalid` |
| `POST /projects` | `CreateProject` | `ProjectReply` (201 new, 200 replayed) | `invalid`, `path_exists`, `project_id_conflict`, `unsupported`, `git_failed`, `git_timeout` |
| `POST /projects/open` | `OpenProject` | `ProjectReply` (201 / 200) | `invalid`, `path_outside_home`, `path_not_found`, `project_exists`, `project_id_conflict`, `unsupported` |
| `POST /projects/clone` | `CloneProject` | `ProjectReply` (201 / 200) | `invalid`, `path_exists`, `project_id_conflict`, `unsupported`, `git_failed`, `git_timeout` |
| `POST /projects/{project_id}/update` | `UpdateProject` | `ProjectReply` (200) | `invalid`, `not_found`, `path_outside_home`, `path_not_found`, `unsupported` |
| `POST /projects/{project_id}/remove` | none | `OkReply` (200) | `not_found`, `project_not_empty` |

- **List:** live projects only, ordered by `last_active_at` desc then `project_id` desc. `q` is a case-insensitive
  substring of `name`. `limit` default 50, max 200. `next_cursor` is null on the last page. No disk access.
- **Create:** makes `<projects root>/<name>` (`path_exists` if anything is there), runs `git init` and an empty first
  commit, then inserts the row and journals `project.created`. `default_harness` null means the server default;
  a harness not enabled here is `unsupported`. `references` start empty.
- **Open:** `path` must be a folder under home that no live project uses (`project_exists`). It need not be a git
  repo; worktree chats, diff and publish then fail with `not_a_git_repo`. `name` null means the folder's base name.
- **Clone:** `url` must be `https://…`, `ssh://…`, `user@host:path` or GitHub `owner/repo` (stored as
  `https://github.com/owner/repo`), never start with `-`, never `file:`. `name` null
  means the URL's last segment without `.git`. Clones into `<projects root>/<name>` with the box's own git
  credentials. No row unless the clone finished.
- **Clone cancel:** `POST /v1/projects/{project_id}/clone-cancel`, no body, always `204` (idempotent). It kills
  that id's running git group, waits until the half folder is removed, and the waiting clone request gets
  `clone_cancelled` (409). A cancel that lands before the clone starts does nothing.
- **Update:** null fields stay unchanged; all null is `invalid`. `references` replaces the whole list (max 20; each
  path an existing folder under home, not the project folder or inside it, unique; `hint` ≤ 200 chars, one line).
  Renaming never moves the folder. Nothing changed: `replayed: true`, no event. Journals `project.updated`.
- **Remove:** refused with `project_not_empty` while the project has an unarchived chat or a worktree not `removed`.
  Sets `removed_at`, journals `project.removed`, never touches the folder. Removing a removed project is `200`.
- `last_active_at` is bumped when one of the project's chats is created or accepts a command.

## Folder browser

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `GET /browse?path=&q=&cursor=&limit=` | none | `BrowsePage` (200) | `invalid`, `path_outside_home`, `path_not_found` |

- `path` is relative to home (absent or empty is home); absolute paths and `..` segments are `invalid`.
- Entries are the folder's direct children: names starting with `.` are skipped, symlinks are followed and skipped
  if they resolve outside home or dangle. `is_dir` follows links; `is_git_repo` means a folder holding `.git`.
- Sorted case-insensitively by name. `q` is a case-insensitive name substring. `limit` default 200, max 500.
- One directory read per page; never a recursive walk. The client builds a child's absolute path as
  `home + "/" + path + "/" + name` and a deeper browse as `path + "/" + name`.

## Chats in projects

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `POST /conversations` | `CreateConversation` | `ConversationCreatedReply` (201 / 200) | as today, plus `not_found`, `not_a_git_repo`, `git_failed`, `git_timeout` |
| `GET /conversations?archived=` | none | `ConversationList` | `invalid` |
| `POST /conversations/{id}/archive` | `ArchiveConversation` | `ArchiveReply` (200) | `not_found` |
| `POST /conversations/{id}/unarchive` | none | `ArchiveReply` (200) | `not_found` |

- **Create:** `project_id` null keeps today's scratch behaviour; `mode: worktree` without a project is `invalid`.
  With a project: it must be live (`not_found`), `cwd` must be null (`invalid`), `harness` null means the project's
  `default_harness`, `mode` null means `in_folder` (cwd is the project folder).
- **Worktree mode:** needs a git repo with a commit (`not_a_git_repo`) and a branch checked out (detached `HEAD` is
  `invalid`). Branch `markhor/<last 12 hex of the chat id>` from `HEAD` (`base_branch`, `base_commit`), folder `<project>/.markhor-worktrees/<conversation_id>`; `.markhor-worktrees/` goes into
  `.git/info/exclude`. Run `git worktree add` first, then one transaction: conversation row (`project_id`,
  `worktree_id`, cwd = worktree folder), worktree row (`active`, kind `folder`), `conversation.created` (with
  `project_id`) then `worktree.created`. A crash between leaves an untracked folder, never a record without one.
- The reply's `project_id` / `worktree_id` echo what was stored. Replays compare `project_id` and `mode` too.
- **List:** `archived` absent or `false` lists unarchived chats; `true` lists only archived ones. Summaries carry
  `project_id`, `worktree_id`, `archived`. A removed project's chats are all archived (removal requires it).
- **Archive:** sets `archived_at` and journals `conversation.archived`; already archived is `replayed: true`, no event.
  Runs keep going. With a live worktree: `remove_worktree: true` runs the removal checks below (reply `worktree` says
  removed or kept with reasons); a kept or unasked `active` worktree becomes `abandoned`. `worktree` is null when
  removal was not asked or the chat has no live worktree.
- **Unarchive:** clears `archived_at`, journals `conversation.unarchived`, moves an `abandoned` worktree back to
  `active`; `worktree` is always null. Already unarchived is `replayed: true`.

## Worktrees

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `GET /worktrees?project_id=` | none | `WorktreeList` (200) | `invalid`, `not_found` |
| `POST /worktrees/{worktree_id}/remove` | none | `RemoveWorktreeReply` (200) | `not_found`, `git_failed`, `git_timeout` |

- **States:** `active` → `merged` (branch merged into `base_branch`, or its PR merged) or `abandoned` (chat archived,
  worktree kept); `abandoned` → `active` on unarchive; any → `removed` (removed by Markhor, or folder found gone).
  Each change journals `worktree.state_changed`. Kind `branch` is an in-folder chat's PR branch with no folder of
  its own (`path` is the project folder); removing it deletes only the branch.
- **List:** records not `removed`, newest first; with `project_id`, that project only, reconciled first. Reconcile
  compares `git worktree list` and `.markhor-worktrees/` with the table: records whose folder is gone become `removed`
  (then `git worktree prune`); unknown folders are returned in `untracked`, never stored or deleted. Without
  `project_id` nothing is reconciled. Boot reconciles only projects that have live records.
- `uncommitted` counts `git status --porcelain` entries; `unpushed` counts commits not on the upstream (no upstream:
  not on `base_branch`). Null when git could not tell. `size_bytes` is null until the size work lands.
- **Remove:** checks, all reported together: `uncommitted_changes`, `unpushed_commits`, `run_active` (a run is
  dispatching or running in its chat). Any failing: `outcome: kept` with every failing reason, nothing changes. All
  pass: `git worktree remove`, `git branch -d`, state `removed`, `outcome: removed`. Already removed or folder gone:
  `outcome: removed`. A manual remove (this route, or archive with `remove_worktree`) of a clean, pushed worktree
  does not need a merge. Automatic cleanup adds `not_merged` (until the project has a remote, merged into
  `base_branch` is enough). Nothing with uncommitted or unpushed work is ever deleted.

## Git actions

| Method and path | Body | Reply | Errors |
| --- | --- | --- | --- |
| `GET /conversations/{id}/diff` | none | `DiffReply` (200) | `not_found`, `not_a_git_repo`, `git_failed`, `git_timeout` |
| `POST /conversations/{id}/publish` | `PublishBody` | `PublishReply` (200) | `invalid` (projectless chat, bad message), `not_found`, `not_a_git_repo`, `run_active`, `no_changes`, `push_rejected`, `gh_missing`, `gh_logged_out`, `git_failed`, `git_timeout` |

- **Diff:** computed on demand, never stored. Working tree (untracked files as `added`, `.markhor-worktrees/` excluded)
  against `base_commit` = merge-base of `HEAD` and `base_branch`. `base_branch` is the chat's worktree record's, else
  the project's current branch (so an in-folder chat on `main` shows its uncommitted changes). Renames detected.
  `branch` is null on a detached `HEAD`. `has_remote` drives the button label ("Publish to GitHub" when false).
- **Diff caps** (`markhor_contract::git`): a file's patch over 256 KiB, or past the 2 MiB total, is `too_large` with its
  byte size; binary files are `binary` with null counts; after 500 files the rest are dropped and `truncated` is true.
- **Publish** converges, so a retry after any failure or timeout is safe; each step is skipped when already done:
  1. `run_active` while a run is dispatching or running in the chat.
  2. An in-folder chat on its base branch first gets branch `markhor/<short id>` and a `branch` worktree record.
  3. Uncommitted changes are committed (`git add -A`); `message` null means the template: chat title, a blank
     line, then one `- <path>` per changed file. Nothing to commit and nothing ahead of base: `no_changes`.
  4. No remote: `gh repo create <folder name> --private --source . --remote origin`; `published_repo_url` is set.
  5. `git push -u origin <branch>`; a rejected push is `push_rejected`.
  6. A GitHub remote gets a PR (reused if one exists for the branch); other remotes leave `pr_url` null.
  7. Stores `pr_url` / `pr_number` on the worktree row and journals `worktree.published`.
- `gh_missing` / `gh_logged_out` (422) are checked only when a step needs `gh`. Markhor never stores tokens.

## Events

| Type | `conversation_id` | `data` |
| --- | --- | --- |
| `project.created`, `project.updated` | null | `ProjectFacts` (whole new state) |
| `project.removed` | null | `{ project_id }` |
| `worktree.created` | the chat | `WorktreeFacts` (state starts `active`) |
| `worktree.state_changed` | the chat | `{ worktree_id, state }` |
| `worktree.published` | the chat | `{ worktree_id, commit, pr_url, pr_number }` |
| `conversation.archived`, `conversation.unarchived` | the chat | `{}` |
| `conversation.created` | the chat | gains `project_id` (absent in pre-v8 events, read as null) |

- `EventEnvelope.conversation_id` is now nullable: null exactly for `project.*` (and, since v11,
  `usage.limits_observed`; see [usage-routes.md](usage-routes.md)). Those are journaled with a NULL
  `journal.conversation_id` and must not touch `conversations.revision`; `journal::append` needs a project variant.
- `markhor rebuild` must replay all of them. Placeholders today: `rebuild-event.rs` returns `Ok(())` for each;
  `NOT_EMITTED_YET` in `crates/server/tests/support/test-fixture.rs` exempts them from the emitted-shape test.
  The server work removes both.

## Storage (schema v8)

`projects` (soft-removed via `removed_at`; unique live `path`; index by `last_active_at`), `project_references`
(ordered by `position`), `worktrees` (one live record per chat and per folder; indexes by project and by live state;
`pr_url`, `pr_number`), and `conversations.project_id`, `.worktree_id`, `.archived_at`. DDL:
`crates/server/src/store/store-schema-workspace.rs`.

## Adapters

`TurnRequest.references` lists the project's reference folders. Adapters ignore it until each agent's flags are
wired (Claude: added dir with edits denied; Codex: writes only to the cwd; OpenCode: permission rules). The server
passes the project's references whose folders still exist (a vanished one is skipped and logged, never fails the turn)
and adds one short line per reference to a new chat's first turn; the stored user block keeps the typed text.
