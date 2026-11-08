# Notices

Parts of this crate follow T3 Code (Copyright (c) T3 Tools Inc., MIT License). The code was rewritten, not
copied verbatim.

- `src/antigravity/antigravity-pin.rs`, `src/antigravity/antigravity-install.rs`: the Antigravity release
  layout, an entry (`agy_acp_server.par`) beside its `localharness_external` harness, and an install that
  refuses an archive missing either (from `apps/server/src/provider/antigravityRelease.ts` and
  `AntigravityInstallation.ts`).

The sign-in browser shim and the other Antigravity sign-in methods (`oauth-business`, `gemini-api-key`,
`agent-platform`) are not ported.
