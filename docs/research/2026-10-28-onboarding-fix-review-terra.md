NEEDS FIX

**Original P1s**

- **STILL OPEN — A saved flow blocks existing users.** [onboarding-gate.ts:46](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-gate.ts:46) checks query status before known chat evidence. If automatic setup is running, a chat is known, and the current server’s chat query fails, the gate still shows the modal. React Query retains prior data after a failed refetch, so this state is possible; a direct probe reproduced it. A pending peer query also keeps the modal open despite a known chat. **Fix:** finish automatic setup as soon as a chat is known, while preserving explicit reruns.

- **STILL OPEN — Add-machine instructions leave an exposed bearer token.** [onboarding-copy.ts:21](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-copy.ts:21) applies `umask 077` only when creating a file. If `hub.token` already exists with mode `0644`—for example, left by the previous instructions—the redirection overwrites it without changing its permissions, exposing the newly minted token. **Fix:** use a securely created, non-overwriting private file, or avoid temporary files altogether.

**New bugs**

- **P2 — An upgrade discards an in-progress explicit rerun.** [onboarding-record.ts:38](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-record.ts:38) treats old records without `rerun: true` as automatic. A user who started “Run setup again” before this PR and reloads after deployment on a server with chats has their saved step silently marked done. The old format did not distinguish reruns. **Fix:** retain the ambiguous legacy step as a nonblocking resume option.

- **P2 — Transfer and registration can use different files.** [onboarding-copy.ts:25](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-copy.ts:25) copies the token to the SSH user’s home directory, while [onboarding-copy.ts:30](/Users/zainzafar/projects/fun/zenro/apps/web/src/onboarding/onboarding-copy.ts:30) reads from the hub shell’s current directory. If that shell is in `~/zenro`, as the setup docs recommend, registration looks for `~/zenro/hub.token` rather than `~/hub.token`; the cleanup command can miss the transferred file too. **Fix:** use the same explicit path throughout.

**Code that could be removed:** The temporary-file creation, copy, and cleanup steps could be replaced by piping the mint command over SSH to `peer add`, which already accepts the token on stdin at [peer-cli.rs:79](/Users/zainzafar/projects/fun/zenro/crates/server/src/peer/peer-cli.rs:79). That would also remove the directory mismatch. Replace the string-only command tests with a behavioral check.

All **98 onboarding tests passed**. The gate and legacy-record scenarios were also reproduced with read-only probes. Confidence: **96%**, based on those probes and source tracing.

🟡 Not checked: browser behavior, live SSH, on-disk permissions, or a full build; both P1s remain.

