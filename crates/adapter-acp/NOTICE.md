# Notices

Parts of this crate are adapted from Zeron's ACP harness (`crates/harness/src/acp/` in the comet
checkout), which is MIT licensed (Copyright (c) 2026 Wing). The code was rewritten, not copied
verbatim:

- `src/acp-update.rs`, `src/acp-tool.rs`: the `session/update` mapping, the text and diff pulled out
  of a tool call, the placeholder-title list and the output truncation on a char boundary (from
  `normalize.rs`: `map_update`, `chunk_text`, `tool_output`, `tool_diff`, `is_placeholder_title`,
  `cap_text`).
- `src/acp-session.rs`: when a failed `session/load` may fall back to a fresh session, and which
  restore method an agent gets (from `mod.rs`: `restore_method`, `session_unrestorable`).
- `src/acp-load.rs`, `src/acp-session.rs`: `session/resume` is preferred when the agent offers it, and a
  `session/load` that replays and then goes quiet for two seconds counts as loaded (from T3 Code,
  Copyright (c) T3 Tools Inc., MIT: `packages/provider-acp/src/server/AcpSessionRuntime.ts`). No polling: the
  wait is one timer that moves with each replay update.
- `src/acp-init.rs`: a reply is judged by its shape (`info` means v2), not its `protocolVersion`, because
  Antigravity reports 2 with the v1 shape; `tests/fixtures/antigravity-initialize.json` is T3 Code's recording
  (`packages/effect-acp/src/client.ts`, `packages/effect-acp/test/fixtures/antigravity-initialize.json`).
- `src/acp-init.rs`: the `initialize` request that declines the client file system and terminal
  (from `mod.rs`: `initialize_params`).

- `src/acp-sign-in.rs`: signing in by sending `authenticate` for the agent's Google method, in a short-lived
  process started in a fixed folder (from `mod.rs`: `sign_in_with`, `sign_in_auth_method`). T3 Code
  (Copyright (c) T3 Tools Inc., MIT) also signs Antigravity in through its ACP `authenticate`.
- `crates/server/src/antigravity/`: the pinned Google archive per platform, the entry name, the Linux `--uid=`
  argument and the archive checks (no escaping path, no links, entry and size limits) follow Zeron's
  `archive_install.rs` and `acp/mod.rs` (`antigravity_archive`, `extract_zip_blocking`). Release 1.4.5 and its
  checksums come from the ACP registry manifest instead of Zeron's 1.2.1 pins. The anchored settings folder
  follows Zeron's `antigravity_paths.rs`.

- `src/acp-model-menu.rs`: the model list and its config option id come from the session's `model` select option
  (flat or grouped, no repeats, 256 at most) before the older `models` block, and switching uses
  `session/set_config_option` when that option exists (from T3 Code, Copyright (c) T3 Tools Inc., MIT:
  `packages/provider-acp-registry/src/server/probe.ts`, `packages/provider-acp/src/server/AcpSessionRuntime.ts`);
  `tests/acp/model-config.rs` follows its `AcpRegistryAdapterV2.test.ts` model switching.

- `src/acp-sign-in-link.rs`, `src/acp-sign-in-callback.rs`, `src/acp-sign-in-stderr.rs`: the Google sign-in link
  rules (Google's consent page, one `state`, a loopback return on a port of 1024 or more), the rules for a
  pasted redirect URL (same origin and path, one `state`, one `code` or `error`, a Google `iss` if any) and a
  browser command that hands the link to Markhor instead of opening a browser (from T3 Code, Copyright (c)
  T3 Tools Inc., MIT: `apps/server/src/provider/antigravityAuthSupport.ts` and `antigravityCallback.ts`). T3
  runs its helper with Node; this one is a `/bin/sh` one-liner. The link line the agent prints on stdout is
  not read; only the browser command's line on stderr is.

- `src/acp-terminal-login.rs`, `src/acp-init.rs`: which `initialize.authMethods` of type `terminal` an agent
  offers, and the command they describe: the agent's launch line plus the method's `args`, with the method's
  `env` laid over a narrow environment (from T3 Code, Copyright (c) T3 Tools Inc., MIT:
  `packages/provider-acp-registry/src/server/auth.ts`, `runTerminal`, and `probe.ts`,
  `terminalAuthCommand`). A method variable that is reserved, a loader variable (`LD_*`, `DYLD_*`) or not
  text refuses the whole method.

- `src/acp-config-update.rs`, `src/acp-watch.rs`: a `config_option_update` replaces the stored model and mode with the
  `currentValue` of the option in that category (from T3 Code, Copyright (c) T3 Tools Inc., MIT:
  `packages/provider-acp/src/server/AcpSessionRuntime.ts`, `handleSessionUpdate`).

- `src/acp-init.rs`, `src/acp-load.rs`: a `session/load` that ends idle answers with the modes and models from
  `initialize._meta` (`modeState`, `modelState`) instead of none (from T3 Code, Copyright (c) T3 Tools Inc., MIT:
  `packages/provider-acp/src/server/runtimeModel.ts`, `syntheticLoadSessionResponseFromInitialize`).

Zeron's permission fallback to the first option when no allow option exists is not ported; see
`src/acp-permission.rs`.

```
MIT License

Copyright (c) 2026 Wing

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
