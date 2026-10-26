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
- `src/acp-init.rs`: the `initialize` request that declines the client file system and terminal
  (from `mod.rs`: `initialize_params`).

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
