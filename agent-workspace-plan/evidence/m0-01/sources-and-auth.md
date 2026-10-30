# Source, license and authentication disposition

Checked 2026-10-23 UTC. Full revisions and fetched-file hashes are in
[source-pins.json](source-pins.json), [schema-pins.json](schema-pins.json) and
[document-pins.json](document-pins.json). Sources establish documented candidates,
not permission for this account or a passed integration.

## Claude

The [legal page](https://code.claude.com/docs/en/legal-and-compliance) permits an
end user to sign in to the unmodified native binary through Anthropic's flow,
including on a hosted platform; collecting/intermediating credentials is
prohibited. This is a candidate for preserving personal subscription use.
The [SDK overview](https://code.claude.com/docs/en/agent-sdk/overview) directs
third-party SDK products to API-key authentication absent prior approval.
Markhor's exact CLI versus SDK route, entitlement and costs remain unselected.
No subscription token was read or repackaged; no API/cloud billing is authorized.

The [programmatic CLI](https://code.claude.com/docs/en/headless) and installed
help show that `--bare` changes configuration discovery and does not use native
OAuth/keychain subscription login. It cannot silently become a subscription-
preserving default. SDK capabilities below do not prove CLI bridge parity.

Installed CLI `2.1.309` matches the
[release](https://github.com/anthropics/claude-code/releases/tag/v2.1.309), published
2026-10-22T22:18:57Z. Public source revision `65823ec...` pins release/docs metadata,
not the proprietary executable's source. The TS SDK `0.3.309` tarball and
`sdk.d.ts` were read without installation/execution. npm supplies no `gitHead`;
changelog parity is not cryptographic proof of package-to-repository build identity.
Both CLI and TS SDK repository licenses reserve rights under Commercial Terms;
the SDK is not MIT. Account/service terms remain separate from code reuse.

## Codex

Installed `0.164.0` is pinned to
[`rust-v0.164.0`](https://github.com/openai/codex/releases/tag/rust-v0.164.0),
commit `6aaac694803004a63c6f393d153c96d22521a6b9` (published 2026-10-23T04:48:10Z).
The annotated tag is `fe3b29455488c2e189e43ad5526a107900c5e1b7`.
Generated default JSON schemas cover 320 files; ClientRequest bytes match the
pinned upstream file. This is offline schema generation, not a provider run.
The [license](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/LICENSE)
is Apache-2.0; [NOTICE](https://github.com/openai/codex/blob/6aaac694803004a63c6f393d153c96d22521a6b9/NOTICE)
also identifies Ratatui MIT material. Preserve applicable notices if reused.

[Authentication](https://learn.chatgpt.com/docs/auth) distinguishes plan access
from separately billed API keys. The
[app-server auth section](https://learn.chatgpt.com/docs/app-server#auth-endpoints)
limits legacy auth to existing local/open-source apps and excludes hosted or
commercial services. Markhor's personal remote use is not assumed exempt.
[SIWC self-hosted VMs](https://developers.openai.com/siwc/token-sharing-open-source/self-hosted-vms)
and [native app-server integration](https://developers.openai.com/siwc/token-sharing-open-source/codex-app-server)
document another plan-usage candidate, with registration, host identity and token
lifecycle requirements. None is selected, registered or implemented here.
No login/security setting or provider credential was changed.

Current [app-server docs](https://learn.chatgpt.com/docs/app-server) call the
command/WebSocket transport experimental and unsupported for production. Treat
that as a release gate, without replacing the required native harness. The docs
say `collabToolCall`; the pinned schema says `collabAgentToolCall`.

## OpenCode / DeepSeek

The user selected installed **2.0.32** (D23); no downgrade/install or auth/billing
change is implied. That version maps to
[tag commit `843a6c...`](https://github.com/anomalyco/opencode/commit/843a6c514e606b436a7fe713422ace0a93ad3d61),
dated 2026-10-16T22:16:52Z. `sst/opencode` redirects to `anomalyco/opencode`.
The v2 tag exists but its release endpoint is 404; `releases/latest` instead
returns legacy `v1.19.4`. Do not choose a version from that endpoint alone.
The plan's [server](https://opencode.ai/docs/server/) and
[SDK](https://opencode.ai/docs/sdk/) links describe legacy routes/package names.
Pinned v2 uses `/api/...`, `@opencode/sdk`, and
[`packages/protocol/openapi.json`](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/protocol/openapi.json).
It declares OpenAPI 3.1.0, protocol info 0.0.1, an experimental surface.

Pinned [auth source](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/server/src/auth.ts)
and [server process](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/cli/src/server-process.ts)
document HTTP Basic/configured or generated password. Startup/pairing can create
or print credentials, so neither was run.
The [DeepSeek adapter](https://github.com/anomalyco/opencode/blob/843a6c514e606b436a7fe713422ace0a93ad3d61/packages/ai/src/providers/deepseek.ts)
uses bearer/API-key authentication to DeepSeek's API. Its
[pricing docs](https://api-docs.deepseek.com/quick_start/pricing/) describe metered
API usage. Existing model/auth/balance are uninspected. No billing switch is
approved. Top-level OpenCode license is MIT; service and dependency terms differ.

## Reference-only repositories

No third-party implementation or asset was adopted; no runtime dependency was
added. Source/license pins are a starting point for a later file-specific reuse
review, not a whole-repository clearance.

| Original source | Revision prefix (full pin in JSON) | Top-level license observed | Disposition |
|---|---|---|---|
| T3 | `66ee628e0875` | MIT | UX reference |
| Zeron | `dd0c36fa3ec1` | MIT | Engine/performance reference |
| Emdash | `029ef2cc1f71` | Apache-2.0 | Workspace/adapter reference |
| Orca | `4ed7fb08af74` | MIT | Remote/mobile reference |
| Pi | `36be9c612e64` | MIT | Reference only; runtime excluded |
| DeepSeek Harness | `687f282e8625` | MIT | Persistence/projection reference |

MIT notices and Apache license/NOTICE/modification obligations must be reviewed
for actual copied files. Bundled dependencies/assets may have different terms.
SQLite/systemd remain design references; no runtime dependency versions have been
selected or tested. Versioning them belongs to target-host validation.
