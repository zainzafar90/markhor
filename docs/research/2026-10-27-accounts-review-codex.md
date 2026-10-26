NO-GO

- **P2 — Live Default folder protection fails with tilde paths.** [account-folder.rs:23](/Users/zainzafar/projects/fun/zenro/crates/server/src/account/account-folder.rs:23): With literal `CODEX_HOME="~/.codex"`, this resolver skips the adapter’s tilde expansion. Canonicalization failure disables the comparison, allowing Default’s actual folder to become another account’s login target. **Fix:** reuse the existing home resolver and fail closed when Default cannot be resolved.

- **P2 — Symlinks are accepted.** [account-folder.rs:51](/Users/zainzafar/projects/fun/zenro/crates/server/src/account/account-folder.rs:51): Recursive creation follows symlinked components and accepts existing directories without verifying `0700`; existing-folder validation also canonicalizes symlinks instead of refusing them. **Fix:** reject symlink components, create the final directory exclusively, verify permissions, and revalidate before use.

- **P2 — Fork can read another account’s folder.** [rewind-fork-cut.rs:123](/Users/zainzafar/projects/fun/zenro/crates/server/src/rewind/rewind-fork-cut.rs:123): For turns Default → Work → Work → Personal, forking the first Work turn selects Work’s session but retains Default’s folder from `read_facts`. The cut lookup then fails against the wrong history. **Fix:** resolve `config_dir` from the selected turn’s account alongside its session.

- **P2 — Removal overlooks retained sessions.** [account-store.rs:167](/Users/zainzafar/projects/fun/zenro/crates/server/src/account/account-store.rs:167): After an open chat switches Work → Personal, Work reports zero chats and can be removed. Switching back then fails despite its retained session. **Fix:** count distinct unarchived chats referencing the account through current selection, sessions, or pending switches.

- **P2 — Scheduled limits still use Default.** [schedule-guard-facts.rs:75](/Users/zainzafar/projects/fun/zenro/crates/server/src/schedule/schedule-guard-facts.rs:75): A scheduled Work chat checks Default’s usage. Work can exceed its configured guard, or be skipped because Default is exhausted. **Fix:** carry the target chat’s account through guard evaluation.

- **P2 — Signed-out runs invalidate the wrong cache.** [dispatch-run.rs:143](/Users/zainzafar/projects/fun/zenro/crates/server/src/dispatch/dispatch-run.rs:143): Work returning `signed_out` invalidates only the agent-wide CLI status. Work remains cached as signed in, and its other parked processes remain until manual Refresh. **Fix:** update the dispatched account’s status and release its parked processes while preserving running turns.

- **P2 — “Continue on Personal” starts no continuation.** [limit-end.tsx:58](/Users/zainzafar/projects/fun/zenro/apps/web/src/accounts/limit-end.tsx:58): The button only switches accounts; it neither enqueues a continuation nor resumes the paused queue. **Fix:** durably switch and enqueue one explicitly requested continuation using the existing deduplicated command path.

- **P2 — Switching misattributes the previous limit.** [limit-end.tsx:35](/Users/zainzafar/projects/fun/zenro/apps/web/src/accounts/limit-end.tsx:35): After Work hits its limit, switching to Personal relabels the same failed run “Limit reached on Personal” and uses Personal’s reset. **Fix:** derive the banner from the ended run’s dispatch account.

- **P2 — Default cannot be offered as an alternative.** [account-limits-model.ts:96](/Users/zainzafar/projects/fun/zenro/apps/web/src/accounts/account-limits-model.ts:96): With one extra Work account and a signed-in Default account, Work’s limit offers no continuation target. **Fix:** include Default using its CLI sign-in status.

- **P2 — Required account defaults are absent.** [conversation-project.rs:137](/Users/zainzafar/projects/fun/zenro/crates/server/src/conversation/conversation-project.rs:137): New chats always receive `account_id: None`; B4’s project-default → agent-default selection is unimplemented. **Fix:** persist those defaults and resolve them centrally during creation.

- **P3 — Credential test checks spelling, not file access.** [account-credentials.rs:65](/Users/zainzafar/projects/fun/zenro/crates/server/tests/account-credentials.rs:65): Constructed filenames or symlink-mediated reads pass this literal scan. It does not prove the required no-credential-open invariant. **Fix:** add runtime file-access checks using synthetic credential files and fake CLIs.

- **P3 — Documented comment rule is broken.** [account-add.rs:27](/Users/zainzafar/projects/fun/zenro/crates/server/src/account/account-add.rs:27): New explanatory comments exceed ENGINEERING’s eight-word limit. **Fix:** remove narration and retain short constraint comments.

Reviewed `acfdfcdf^1 → acfdfcdf`. Passed: 55 focused web tests, contract/handoff tests, web type/lint/format checks, Rust formatting, and an in-memory v40 migration probe. Rust integration tests were blocked by the read-only sandbox; clippy/build and browser/native CLI behavior remain unverified. No files changed.

Confidence: **95%**, based on source traces and executable web/SQL probes.

