# Zenro transcript baseline and queue intake

Shared React/TypeScript/Vite browser baseline for desktop and narrow mobile.
The transcript views are read-only synthetic data, and their composer is
explicitly unavailable. No native adapter or production gateway is
implemented here.

## Queue intake (`src/intake/`, M1-04 / INTAKE-02)

Sidebar → **Queue intake**, or open `#intake`. It talks to the real loopback
intake server (`crates/intake`) with a device token typed into a password
field. The token stays in memory for the tab: it is never saved or put in a
URL. Only `http://` loopback server roots are accepted, and that is checked
before any token is sent.

- **Explicit send only.** Each send gets a new command ID. The exact request
  body is frozen and saved to `localStorage` *before* the POST, with one key
  per command so distinct command IDs do not overwrite each other. Metadata
  writes for the same ID can overlap; refusals remain unconfirmed regardless
  of attempt counts. If the save fails, nothing is sent.
- **Uncertain outcomes stay visible.** A lost reply, a timeout, a disconnect
  or a GET 404 leaves the message "Not confirmed". **Retry** resends the
  identical body under the same ID, and **Check server** only asks (GET).
  Reconnecting checks unconfirmed messages automatically, but never resends
  them.
- **Accepted means stored and queued, not running.** No runner exists. The
  server queue shows server positions and order. If a refresh fails, the last
  server data stays on screen and is labelled as possibly stale.
- **Conflicts and refusals are kept.** A 409 same-ID conflict keeps the
  original text and is never resent. Other refusals stay unconfirmed until
  actual server proof resolves them. "Copy to new draft" creates a new,
  unsent intention.
- **Drafts are tab-local** (`sessionStorage`) and are never submitted
  automatically.
- **Local state shows before connecting.** After a reload, or while the
  server is unreachable, the saved target's drafts and pending messages
  (with their full command IDs) still show. Sending, checking and retrying
  need a connection with a verified server environment.
- **Cross-tab attempts are tracked per attempt ID.** A refusal in one tab
  never settles a command another tab may have stored.

**Pending Sol re-review:** the persisted-record P2 reported on `3109aca` has
a bounded repair from base `5e85bee`. Complete receipts must match the frozen
intent; invalid states, fields, bodies, keys or receipts remain unreadable with
raw bytes untouched and no send/Hide/prune effect. The new regressions failed
before the fix; the current follow-up also restricts bodies to the exact four fields emitted by
`freezeIntent`, refusing added settings before any POST. The Node suite passes
64/64. The coordinator's focused desktop reload smoke also passed: corrupt
records stay unreadable and untouched, valid Send/reload/Hide work. Browser-slice
acceptance remains held for Sol final re-review. See
`agent-workspace-plan/evidence/m1-04/body-binding-repair.md` and
`agent-workspace-plan/evidence/m1-04/browser-body-smoke.md`.

QA uses the loopback fixture: `cargo run --example browser_fixture`, described
in `agent-workspace-plan/evidence/m1-04/README.md`. The pure modules are
covered by `tests/*.test.mjs`, which use Node's built-in test runner and type
stripping with no packages.

Use the fixture README at `../../fixtures/history/README.md` to generate/build/run.
Pinned package versions and registry integrity records are in package.json and
pnpm-lock.yaml. Dependencies came only from npm; install used `--ignore-scripts`.
The generated lockfile exceeds source-file line limits by design; do not split it.

```sh
pnpm --dir apps/web run typecheck
pnpm --dir apps/web run build
pnpm --dir apps/web run lint
pnpm --dir apps/web run format
```

TanStack Query owns fixture pages: maximum four pages / 400 blocks per fixture,
three fixed fixture identities, sixty-second inactive detail collection. TanStack
Virtual mounts only the visible blocks plus overscan. Heavy code/diff/single-line
previews have their own virtual line viewport and bounded forty-line requests;
inactive range queries are collected immediately. This is not full-history search.

Prepends restore a stable visible block ID/pixel anchor, including fixed-size
cache-window eviction. Loading older is deferred if it would evict the visible
last page; move toward older content first. There is no implicit provider action.

Baseline measurements are explicit fixture diagnostics: request bytes/timing,
input-to-two-RAF stable-content samples, and a three-second sinusoidal scroll trace.
RAF cadence is not a compositor FPS measurement, Lighthouse or a release gate.
The samples are not sufficient for a final warm-switch/performance pass.

Known limits: plain escaped Markdown text, no Markdown worker/highlighter, no full
copy/search UI, no streaming or saved reading position, only fixed fixture IDs,
no physical-phone/keyboard-open test or attributable memory profiler. Native
execution and durable queues remain separate planned milestones. No reference UI
assets/branding or provider implementation was copied.
