# Notices

Parts of this crate are ported from T3 Code (MIT License, Copyright (c) 2026 T3 Tools Inc.). The code was rewritten in
Rust, not copied:

- `src/agent-cli/agent-cli-update-plan.rs` and its tests: which install a Codex update may touch. A standalone install
  (a path with `/packages/standalone/`) runs `codex update` with `CODEX_HOME` set to the folder that holds it. An npm
  global (`/lib/node_modules/@openai/codex/`), bun or yarn install gets its package manager's command, and any other
  install is left to the user (from `apps/server/src/provider/Drivers/CodexDriver.ts` and
  `packages/provider-core/src/server/maintenanceResolver.ts`). pnpm, Volta, mise and Homebrew installs are not ported.

MIT License text: Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal in the Software
without restriction, including without limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to
whom the Software is furnished to do so, subject to the following conditions: The above
copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR
A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.
