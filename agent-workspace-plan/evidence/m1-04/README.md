# M1-04 / INTAKE-02: body-binding repair pending Sol re-review

Current: Sol re-review of `60e9875` closed the receipt/state cases and found
one remaining body-settings P2. The native builder now restricts saved bodies
to the exact four-field bytes emitted by `freezeIntent`. Model and policy
override regressions failed before the fix; final **64/64 Node**, **49/49 Rust**,
TypeScript, lint/format, Vite, Rust fmt/Clippy and plan checks succeeded.
[Body repair](body-binding-repair.md), [captured checks](body-check-results.json),
[two-file source hashes](body-source-files.sha256), [provenance](body-provenance.json),
and the unchanged [Sol report](review-60e9875.md) are the latest packet.
Focused desktop browser smoke on committed `8a552c9` passed:15 invalid raw
records retained exactly, no invalid accepted/actions/POSTs, valid Send/reload/Hide
controls worked, console capture empty. [Observed results](browser-body-smoke.md)
and [artifact hashes/raw synthetic snapshots](browser-smoke-provenance.json).
Acceptance remains held pending Sol final re-review.
The earlier browser runtime pass on `60e9875` covered receipt/state damage,
not the newly reported executable body extras. It does not close this P2.

## Previous receipt/state repair checkpoint

Current repair verification: 2026-10-23 UTC, from clean `phase/m1` base
`5e85beee4694d1b34ba7fda37546ac0dd357559d`. Native Claude Code 2.1.309 session
`eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37` was the sole implementation writer.
Both native invocations completed; the coordinator archived evidence and
updated documentation after they stopped. Policy, authentication and billing
settings are unchanged.

**Hold acceptance pending Sol re-review.** The persisted-record P2 reported on
`3109aca` has a bounded repair: typed fields, key/body/intent binding, explicit
accepted state, and a complete matching receipt. Invalid records stay unreadable,
with raw bytes untouched and no list/send/Hide/prune effect.

- Final Node suite: **62/62** (39 top-level tests + 23 subtest cases). New cases
  failed before the respective fixes. Initial repair passed 60/60; the explicit
  accepted-state guard and two regressions then produced the final 62/62.
- Rust: **49/49** in the first repair pass, plus fmt and Clippy. No Rust input
  changed in the subsequent web-only guard, so that capture is reused.
- Final TypeScript, oxlint, oxfmt, Vite build and plan checks succeeded.
- **Module-level proof only:** no browser runtime check was run for this repair.

[Repair details](repair-intake-06.md), [captured commands/results](repair-check-results.json),
[six changed source/test hashes](repair-source-files.sha256), and
[provenance/native invocation metadata](repair-provenance.json) are the new packet.
The [original Sol report](review-3109aca.md) remains unchanged; its
[disposition](review-disposition-3109aca.md) records the repair as pending review.
The earlier native authentication failure is historical. The same CLI/environment
reported logged in in the approved normal macOS context and not logged in under
the restricted outer executor; the underlying access mechanism is not established.

## Previous browser checkpoint: source `3109aca`

The sections below describe the earlier browser implementation/QA, before this
repair. [Verification](verification.md), [check records](check-results.json),
[browser observations](browser-qa.md), [44-file source hashes](source-files.sha256),
[native authentication failure](native-blocker.md) and
[artifact provenance](artifact-provenance.json) remain historical evidence for
`3109acae946846e09d2d850bc0918445797e807f`, stacked from
`85e902859fe2e4e01fda82ea8bfdcbb33ae48c41`. That checkpoint passed 34 Node /
49 Rust tests and bounded real desktop UI cases. Its tests did not cover the
persisted-receipt P2; the repair packet above adds that evidence.

Only bounded durable intake (`c8fcff3`) and CORS (`85e9028`) are accepted.
Device disconnection evidence is **simulated** through a loopback proxy. Physical
mobile/offline, two physical devices, native dispatch/ownership,
SSE/reconciliation, Linux and full M0/M0-05/M1 gates remain unverified.

## Node startup: history, diagnosis and resolution

1. **First attempt (builder).** `NODE_DISABLE_COMPILE_CACHE=1
   /Users/zainzafar/.hermes/node/bin/node --version` ran once and aborted
   with exit 134 in `node::InitializeOncePerProcessInternal`. There was no
   message and no violation text. The builder's guess at the time, that the
   Node install needed broader reads, is **withdrawn**.
2. **Diagnosis (coordinator, read-only kernel logs and binary).** For PID
   25365 (tool `toolu_01Sju5fQr1zZwmwfPWGt5fdK`), the sandbox denied
   `file-read-metadata` on the session task output file, among other things.
   Node's startup `fstat` on its own stdout therefore failed.
3. **Grant (user-approved, then applied).** The user approved read access to
   this session's output folder only. The coordinator appended the literal
   `allowRead` directory
   `/private/tmp/claude-501/-Users-zainzafar-projects-fun-markhor/eb931c41-fef0-4d5c-b5cb-e4b30fc2fb37/tasks`.
   - Installed 2.1.309 maps this to a recursive `file-read*` subpath, which
     includes metadata.
   - New policy SHA-256:
     `f875954daea1a6a2c93c1807e76bbd43536222f25e8fd9541031c0da5fd51959`
     (previously `bc882b77…bf2c73`). All other fields are unchanged.
   - There is no broad tmp, sysctl or syslog grant.
4. **The single authorized retry:** `NODE_DISABLE_COMPILE_CACHE=1
   /Users/zainzafar/.hermes/node/bin/node --version` returned **`v22.23.1`**,
   exit 0.

## Checks actually run (direct, literal approved commands)

**First run, on the previous pass's source, before this pass's repairs:**
- `tsc --noEmit`: pass.
- `node --test apps/web/tests/*.test.mjs`: **30/30** pass, so the
  WebCrypto/Rust fingerprint vector matched on its first execution.
- oxlint: 7 warnings (`no-array-sort`/`no-array-reverse`,
  `consistent-function-scoping`), no errors.
- `oxfmt --check`: 14 files unformatted, as expected, since formatting could
  not run earlier.

**After the repairs below, on the final source:**
- `oxfmt --write`, then `--check`: clean, 40 files.
- `tsc --noEmit --project apps/web/tsconfig.json`: native success.
- `oxlint …`: native success, **0 warnings**. All earlier warnings were fixed in the
  code, not suppressed. One new `consistent-function-scoping` warning was
  fixed the same way.
- `node --test apps/web/tests/*.test.mjs`: **34/34** pass:
  - crosstab 4, environment 4, fingerprint 2, storage 9, submission 9,
    target-queue 6.
- `vite build apps/web`: native success, 92 modules.
  - The only output is 15 `MODULE_LEVEL_DIRECTIVE` "use client" warnings from
    the third-party `@tanstack/react-query` bundle.
- Rust (`CARGO_HOME=/tmp/markhor-m1-builder/cargo-home` prefix):
  - `cargo fmt` and `--check`: clean.
  - `cargo clippy --all-targets -- -D warnings`: native success, which compiles the
    changed fixture example.
  - Final direct `cargo test -q 2>/dev/null`: **49/49**, across 14 nonzero
    groups and 17 summaries. Stderr was suppressed; process status was not
    masked by a pipeline. Exact command and success fields are archived.
- Plan checker: PASSED (30/53/25/3).

The record and store types moved into a types-only `pending-types.ts`.
Modules the tests
import keep no runtime relative imports, because tsconfig forbids `.ts`
specifiers while Node's type stripping needs them.

## Repairs in this pass (after a static coordinator review)

1. **Same-ID cross-tab race.**
   - Records now hold per-attempt IDs (`attempts` and `definiteAttempts`,
     record version 3). They are merged as set unions across tabs.
   - **Final P2 correction:** localStorage writes from two tabs can overlap
     and lose an attempt ID, so the attempt sets are informational only. An
     generic HTTP refusal without proven conflict never settles a record:
     there is no `rejected` state, and refused records stay `unconfirmed`
     with text saying an earlier or other-tab attempt may still be stored.
   - Only a verified matching receipt (`accepted`) or a proven different
     intent under our ID (`conflict`) settles a record. A merge never
     downgrades a stored proven state.
   - **Hide** re-reads the stored record and removes it only if that copy is
     `accepted` or `conflict`; a caller's stale copy is not trusted.
   - **Tradeoff (conservative retention):** refused commands are never
     hidden or pruned. They can only be checked, retried under the same ID,
     or copied to a new draft. No locks or CAS were added.
   - **Tests:** `intake-crosstab.test.mjs` uses two stores over shared
     storage and gated fetch promises. It covers both start orders, a lost
     overlapping write followed by a refusal (still unconfirmed, Hide
     refused), and Hide judging the stored copy rather than a stale one.
2. **Offline recovery visibility.**
   - The selected target (saved address and conversation, never the token) is
     shown at load. Local drafts, pending messages with their full command
     IDs, and unreadable-record notices all display before connecting and
     while the server is unreachable.
   - Sending, checking and retrying require a connection with a verified
     environment. The composer explains why sending is blocked; drafting
     always works.
3. **Fixture identity.** Each run has its own public environment ID,
   `env-browser-fixture-<unix>-<pid>`, which is stable within the run. It is
   shown on the control page and in the startup output.
4. **Simulated transport disconnection.** A control toggle closes every
   request to the proxy (`:7411`) unanswered until reconnected:
   reads, preflights and sends. The control port, the direct API, OS
   networking and real devices are unaffected. The log labels these entries
   "SIMULATED DISCONNECT".
5. **Receipt proof.** The control log shows `receipt_sha256`, the hash of
   the frozen receipt JSON only. A 201 and its later 200 replay for the same
   ID must show the same hash. Headers and tokens are never logged.
6. **Queue cache key** now includes the environment ID.

## Fixture usage and actual run

```sh
CARGO_HOME=/tmp/markhor-m1-builder/cargo-home cargo run --manifest-path crates/intake/Cargo.toml --example browser_fixture
NODE_DISABLE_COMPILE_CACHE=1 /Users/zainzafar/.hermes/node/bin/node apps/web/node_modules/vite/bin/vite.js apps/web --host 127.0.0.1 --port 4173 --strictPort
```

Settings:
- UI: `http://127.0.0.1:4173/#intake`.
- Server address: `http://127.0.0.1:7411` (fault proxy) or `:7410` (direct).
- Conversation: `conv-browser`.
- Tokens: mac `test-mac-token-0123456789abcdef0123456789`, phone
  `test-phone-token-0123456789abcdef012345678`.
- Control page: `http://127.0.0.1:7412`.

A restart creates a new environment, so stale records show as "belongs to
another server environment".

The actual coordinator QA launched the existing executable linked inside
Claude's sandbox, not Cargo outside that sandbox. Both QA processes were
stopped with Ctrl-C and confirmed absent; listener inspection found none on
4173/7410/7411/7412. Temporary tabs closed. The ignored synthetic database was
retained. See [browser-qa.md](browser-qa.md) for environment, IDs and cleanup.

## Limits

- **Desktop QA:** recorded browser cases include lost-response replay, conflict,
  reload recovery, simulated disconnect without automatic POST, server ordering,
  slow/late replies, target isolation and keyboard send. Final captured warn/error
  console log (limit 100) was empty.
- **Screenshots:** rendered in the coordinator conversation; no supported local
  file export was available. No repository screenshot files are claimed.
- **Mobile:** viewport request 390×844 did not take effect; DOM/screenshot remained
  1280-wide. Mobile and physical-device/offline behavior remain unverified.
- **Concurrent refusals** remain unconfirmed until a verified matching receipt or
  proven conflict. A retry alone never settles an identity.
- **Old records:** older record versions (unverified builds only) are shown
  as unreadable and are not migrated. Current v3 accepted-receipt validation
  is incomplete: the open P2 above must be fixed before acceptance.
- **Not covered:** SSE or snapshot replay, native runner, ownership or
  dispatch, and the full T08/T29 two-device native slice.
- **Open gates:** M0, M0-05 and Linux.
- **Native continuation:** the final documentation-only resume failed
  `authentication_failed` before any tools ran. No auth retry or settings change;
  the user was informed to restore the existing permitted login.
