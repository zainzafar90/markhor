# Markhor engineering base

These rules apply to all Markhor code. Where they conflict with older plan docs, these win. Changing one takes an explicit decision from Zain.

Stack: Rust/Tokio + SQLite (server), React/TypeScript/Vite (shared Mac and mobile UI), pnpm.

## Priority

1. Correctness and preserved rules
2. Readability
3. Clear ownership
4. Easy to change and test
5. Abstraction, last

## Solution order

Stop at the first step that works:

1. Does it need to exist? If not, skip it.
2. Is it already in this repo? Reuse it.
3. Does the standard library do it?
4. Does a native platform feature cover it (CSS, a DB constraint, a browser input)?
5. Does an installed dependency solve it? Never add a dependency for a few lines.
6. Only then: the minimum code that works.

## In code: do

- **Files:** 200 lines max, any file type. One concept per file. Kebab-case names that carry the
  domain (`intake-command.store.rs`, not `store.rs`).
- **Folders:** by domain or feature, not by type. About 15 files before splitting.
- **Functions:** small and pure where possible. Keep I/O and mutation at the edges.
- **Components:** under 200 lines, one job each.
- **Control flow:** always multiline with braces. Guard clauses. Shallow nesting. No nested ternaries.
- **Names:** name business decisions (`canSteerTurn`), not every expression. One word per concept.
- **Spacing:** blank lines between declarations and logical steps, enforced by a lint rule
  (`code-spacing`).
- **Contracts:** explicit inputs and outputs at every boundary. Validate untrusted input there;
  types don't validate runtime data.
- **States:** model alternatives as discriminated unions (TS) or enums (Rust). Keep absent, empty,
  invalid, zero, failed and unknown distinct.
- **Errors:** handle them explicitly. Separate an expected rejection from an infrastructure failure
  and a bug. Catch only to recover, translate, add context or report.
- **Config:** loaded and validated in one module, failing fast on missing values.
- **Logging:** enough context to debug, never secrets or credentials.
- **Comments:** only when deleting one would let someone break a rule. Use `/* */`, 8 words max,
  naming the constraint. Never narrate code or history.

## In code: don't

- No `utils`, `helpers`, `common`, `misc` or `manager` modules.
- No interface with one implementation, factory for one product, base service, registry, event bus
  or DI container where plain functions work.
- No scaffolding "for later", no dead code, no compatibility code without a named consumer.
- No `any`, `@ts-ignore` or `as unknown as X`. Rust: no `unwrap()`/`expect()` outside tests.
- No package-wide `types.ts`. No default exports unless a framework needs one. No circular imports.
- No untrusted input in SQL, shell commands or `eval`. No secrets in client code.
- Never turn a failure into success, an empty list or a default value.
- Never weaken a test, type check or lint rule to go green.
- Copy once is fine; extract on the third copy.

## Server (Rust)

- Transport stays thin: receive, validate, authenticate, call one operation, map the result.
- Each rule has an owner function that is directly testable. No rules in handlers or serializers.
- Each operation owns its transaction. Helpers never commit.
- Concurrency uses a real mechanism (conditional update, constraint, lock), not just a transaction.
- Every external call has an explicit timeout and one owner of its retry policy.
- **A timeout is an unknown outcome, not a failure.** Never auto-retry a write without a proven
  dedupe contract.
- Every effect has a durable state: not started, pending/unknown, succeeded or failed.
- Clean up resources explicitly. Pool connections.
- Rate-limit and authenticate at the edge, even on loopback.
- `cargo fmt`, `cargo clippy -D warnings` and tests must pass.

## UI (React/TypeScript)

- Each kind of state has one owner: server data in the fetch cache, shareable view state in the URL,
  form state in the form, everything else local. Derive values; don't sync copies.
- The server owns durability. The client keeps drafts and retries with the same command ID, nothing more.
- Handle loading, error, empty, populated, pending and failed states on purpose.
- Keyboard, focus, labels and semantic controls are not optional.
- Use named exports. Annotate exported return types. Oxlint + Oxfmt.

## Tests

- Bug fix: write a failing test first.
- New module: its tests ship in the same change.
- Test behavior and rules, not private structure. A mock doesn't prove a DB, transaction or
  concurrency guarantee.
- Non-trivial logic leaves at least one runnable check behind. Trivial code needs none.

## Outside code

- Read and trace the real flow before changing it. Fix the root cause in the shared function, not each caller.
- Keep refactors, moves and behavior changes in separate commits.
- Run the real format, lint, type, test and build commands before claiming done. Never claim an unrun check passed.
- Say what wasn't verified.
- Anything deferred gets a debt entry right away.
- Use local commits on the phase branch. No push, deploy, credential or billing change without Zain's OK.
- Proof is a passing test or a running app, not a document. Write evidence only for real runtime gates.
