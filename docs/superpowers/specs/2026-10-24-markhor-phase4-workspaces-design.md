# Markhor phase 4: workspaces

Status: **approved to build, lean scope** (2026-10-24). Builds on the phase 1–3 contracts. Every *call* here is the
integrator's unless marked as Zain's.

## Why

Zain runs 3–4 projects at once. A project is a folder: usually he creates it (rarely clones), then asks the agent to
look at sample folders elsewhere and build. Today Markhor has only flat chats with a scratch folder each. Phase 4 gives
chats a home, lets agents work in isolated worktrees, and adds the Mac as a second place to run, all with T3 Code's
defaults (Zain: "defaults as T3 unless you know better").

Two pains Zain has seen in T3 that Markhor must not repeat:
- worktrees pile up with no record of where they came from or when they can go;
- app state grew 600–800 MB a day from stored PR and diff history.

## Model (same as T3 Code)

- **Environment:** one running Markhor server with its machine, folders, agent logins and journal. Today: the VPS.
  Phase 4 adds the Mac. Every reply already carries `environment_id`.
- **Project:** a folder record inside one environment.
- **Chat:** the conversation and its work, inside a project, or projectless with a scratch folder (today's behaviour).

## Goals

1. Projects: create, open, clone; chats belong to a project.
2. Worktree chats with full lifecycle tracking and safe cleanup.
3. Read-only reference folders with a one-line hint.
4. Git actions: diff and "Commit, push & create PR".
5. A second environment on the Mac, paired from the same web app.
6. No stored diff or PR history: git holds it.

## Non-goals

Orchestration between agents (phase 5); cloud environments; several users on one install; the final sidebar look
(designed with Zain when this lands; wave A's style carries over meanwhile).

## Anti-goals

- Deleting anything with uncommitted or unpushed work.
- Copying diffs, PR bodies or file contents into Markhor's database. Git is the source of truth.
- Agents writing to reference folders.

## 1. Projects

- **New project:** a name; Markhor creates `<projects root>/<name>` (default `~/projects`) and runs `git init` with an
  empty first commit, so worktrees and diffs work from day one.
- **Open folder:** a folder browser limited to the environment's home directory; symlinks resolved and checked
  against that root; no hidden system paths.
- **Clone:** a git URL into the projects root, behind "More", since Zain rarely uses it. Uses the box's own git
  credentials; Markhor never stores them.
- A project has: name, path, environment, default agent, reference folders, created and last-active times.
- Removing a project removes Markhor's record only, never the folder.

## 2. Worktree chats

- New chat choice: **In folder** (default, like T3) or **Worktree**.
- A worktree chat gets branch `markhor/<chat short id>` from the project's current `HEAD`, at
  `<project>/.markhor-worktrees/<chat id>/`. Markhor adds `.markhor-worktrees/` to `.git/info/exclude`, never to the
  project's `.gitignore`, so the repo isn't dirtied.
- **Markhor owns a `worktrees` table:** chat, project, path, branch, base commit, created time, and a state:
  `active` → `merged` | `abandoned` → `removed`.
- **The sidebar and session panel show each worktree's state,** with uncommitted and unpushed counts from git.
- **Cleanup rules:**
  - automatic only when the branch is merged into its base (or its PR merged), there are no uncommitted changes,
    and there is nothing unpushed. Then the worktree folder is removed and the branch deleted locally;
  - archiving a chat offers removal, with the same three checks; any failing check keeps it and says why;
  - a "Worktrees" view per environment lists all of them with size on disk and a Remove button guarded the same way.
- **Reconcile:** at boot only for projects that have worktree records, and for any project when it is opened, so
  thousands of projects cost nothing at startup. Compare `git worktree list` with the table. Folders Markhor doesn't know about
  are shown as "untracked", never deleted. Records whose folder is gone are marked `removed`; `git worktree prune`
  runs only for those.

## 3. Reference folders

- Per project: a list of folders, each with an optional one-line hint ("card patterns are in src/components/cards").
- Read-only for agents: Claude gets the folder added with edits to it denied; Codex reads anywhere and writes only to
  the project; OpenCode through its permission rules. Exact flags per agent are the builder's to confirm.
- Markhor adds one short line per reference to the start of each new chat, so agents go straight to the right place
  instead of exploring. Nothing is copied or pre-loaded into context.

## 4. Git actions

- **Diff pane:** computed from git on demand, working tree against the base branch; never stored. Per-turn diffs
  need snapshot commits and wait for phase 6, so nothing hidden piles up in repos.
- **Commit, push & create PR:** one button, as in T3. The commit message is an editable template from the chat title
  and changed files (no extra agent run). It pushes the branch and opens the PR with the box's own `gh` login. If
  `gh` is missing or logged out, the button says so; Markhor stores no tokens.
- **In-folder chats** on the base branch first create branch `markhor/<chat short id>` for the PR; Markhor tracks it
  like a worktree branch for cleanup.
- **Chat archiving** (new): hidden from the sidebar, reversible, events `conversation.archived` and
  `conversation.unarchived`; archiving a worktree chat offers removal under the cleanup rules.
- The PR's URL and number are the only PR facts Markhor keeps.

- **No remote yet** (new projects): the button reads "Publish to GitHub" and creates a private repo named after the
  folder with the box's `gh` login, then works as above. Until a project has a remote, a worktree counts as safe to
  clean up once merged into its base branch.

## 5. The Mac environment

- `deploy/macos/install.sh` installs Markhor as a launchd user agent, bound to the Mac's Tailscale address, the same
  way the Linux installer works.
- Pairing stays as today: open each environment's link once per browser. The web app remembers each pairing and
  merges their projects into one sidebar, labelled with where they run. Each server allows the other's address
  through an install flag. Nothing new is stored on the servers.
- When the Mac sleeps, its projects show as offline; their history stays on the Mac and returns when it wakes.
- Both servers use the same scheme: if the VPS uses Tailscale HTTPS, the Mac must too (browsers block mixed content).

## 6. Storage

Markhor never stores diffs, PR bodies or repo contents (code, images, videos); git and the folders hold them. Markhor
keeps only the journal, its projections, chat attachments and large tool outputs, as today.

## Later (not this phase)

Worktree size warnings, a storage bench and disk-use view, blob compaction, per-turn diffs, servers pairing each
other automatically, the final sidebar look.

## Contract additions

Events `project.created`, `project.updated`, `project.removed`, `worktree.created`, `worktree.state_changed`,
`conversation.archived`, `conversation.unarchived`; a conversation gains `project_id` and `worktree_id` (both
nullable); routes for projects, folder browsing (read-only, home-limited), worktrees and the git actions. Golden
fixtures, Rust and TS readers, `markhor rebuild` parity, as before. All new inputs (paths, names, URLs) are validated
server-side; folder paths never leave the home root.

## Done means

- Rust and web checks pass; all bench gates still pass.
- Kill -9 during worktree creation and during cleanup leaves no lost work and a correct table after reboot.
- Tried on the VPS and the Mac with all three agents: new project, worktree chat, commit and PR, cleanup after
  merge.

## Calls made (Zain: "keep it lean, T3 defaults")

- New projects get `git init` and an empty first commit; "Publish to GitHub" makes a private repo.
- Worktree branches are `markhor/<id>` under `.markhor-worktrees/`, excluded via `.git/info/exclude`.
- Automatic cleanup only after merge, with nothing uncommitted or unpushed; everything else asks.
- Pairing once per browser; no server-side peer store.
- The project list and folder browser stay fast with thousands of repos (paged, searched, no full disk walk).
