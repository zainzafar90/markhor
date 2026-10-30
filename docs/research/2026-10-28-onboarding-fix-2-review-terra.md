NEEDS FIX

Reviewed PR head `8d58b550` against `origin/main` at `80ce1ca8`. Main advanced during the review, but the three-dot diff remained identical. File and line references below are from the PR head; the checkout remains on main.

**Prior findings**

- **CLOSED — P1: known chats blocked by a saved flow.** With a known chat, both a failed refetch and a pending peer query now return `finish-silently` for automatic setup (`apps/web/src/onboarding/onboarding-gate.ts:45`). An explicit rerun still opens. A related uncached-query case remains below.
- **CLOSED — P1: newly minted token exposed through an existing `hub.token`.** The new command pipes the token instead of overwriting that file (`apps/web/src/onboarding/onboarding-copy.ts:22`). Existing exposed files and their old tokens are not removed or revoked.
- **STILL OPEN — P2: an upgrade can discard a legacy rerun.** If chat loading is pending, the legacy step opens (`onboarding-gate.ts:53`). Moving to another step marks it `auto` (`apps/web/src/onboarding/onboarding-flow.tsx:57`); when a chat then arrives, the flow is silently finished. A branch-function probe reproduced this sequence. Preserve the legacy mode while navigating, until the user explicitly resumes or completes it.
- **CLOSED — P2: transfer and registration use different files.** There is no transfer file in the new pipeline.

**Additional findings**

- **P1 — A failed uncached chat query still opens a blocking saved flow.** For an automatic or legacy running record, `current: failed` and `anyChats: false` returns `show` (`onboarding-gate.ts:53`). If another device already created a chat but this page has no cached result, the modal opens and Escape cannot dismiss it (`onboarding-flow.tsx:49`, `onboarding-flow.tsx:156`). Offer a nonblocking resume while chat status is unknown. This is a related pre-existing edge; the previously reported *known-chat* cases are fixed.
- **P2 — The add-machine command depends on an unconfigured SSH route and PATH.** It connects from the hub into the new machine and invokes bare `markhor` (`onboarding-copy.ts:22`). The Mac installer places the binary at `~/.local/bin/markhor` (`deploy/macos/install.sh:43`, `deploy/macos/install.sh:141`), which a non-interactive SSH shell need not have on PATH. It also fails if the Mac has no SSH server enabled, although the documented VPS setup establishes SSH in the other direction (`docs/vps.md:33`). Run the pipeline from the new machine over the documented connection to the hub, using the installed paths, or make those prerequisites explicit.
- **P2 — SSH startup output can be saved as the token.** If the remote shell prints a single-word line such as `READY` before running Markhor, `peer add` reads that first line (`crates/server/src/peer/peer-cli.rs:79`) and accepts it as a token (`crates/server/src/peer/peer-store.rs:101`). It reports the peer saved, but authentication fails. Validate the expected minted-token output and surface extra output or SSH failure before saving.
- **P2 — Failed registration leaves an orphaned device authorization.** For example, a peer name of `Mac` is rejected only after stdin has been read (`peer-cli.rs:49`, `peer-store.rs:73`). By then, `device add` has persisted the new device (`crates/server/src/access/device-store.rs:152`); its token is lost with the pipe, and retrying mints another. Validate inputs before minting and provide cleanup or reconciliation when registration fails.
- **P3 — The resume button can appear without its positioning styles.** The host can render it before the lazy flow and its stylesheet finish loading (`apps/web/src/onboarding/onboarding-host.tsx:48`, `onboarding-flow.tsx:30`). During that interval it is an extra in-flow child of the application grid (`apps/web/src/styles/shell.css:1`). Load the button’s positioning rule with the host.

The CLI arguments themselves match the source: `device add` prints the minted token, and `peer add` reads the first stdin line; both accept `--data-dir`. After replacing placeholders, the quoted remote `~/.markhor` expands on the remote machine and the other expands on the hub. Custom data directories require changing the command.

**P3 copy issue:** “never to a file” is inaccurate (`onboarding-copy.ts:20`). The token is absent from shell history and process arguments for this pipeline, but the hub stores it in plaintext in mode-0600 `peers.json`, via `peers.json.tmp` (`peer-store.rs:9`, `crates/server/src/access/private-file.rs:38`). The new machine stores its hash.

**Removable code:** Replace the command-word parsing helpers and string-only assertions in `apps/web/src/onboarding/onboarding-copy.test.ts:6` with a behavioral check of the pipeline and its failure cases.

The 31 targeted branch tests passed when loaded from Git into Node in memory. Direct probes reproduced the legacy race and uncached-query behavior. Confidence: **95%**, based on those probes and CLI source tracing.

🟡 Not checked: browser behavior, live SSH, a full build, or integration tests.

