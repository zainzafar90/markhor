# Notices

Parts of this crate follow T3 Code (Copyright (c) T3 Tools Inc., MIT License). The code was written
for Markhor, not copied.

- `src/newchat/newchat-acp.rs`: the installed ACP agents are offered as New chat choices, each with its own
  model list, and a chat starts on the chosen one (behaviour from `packages/provider-acp-registry`, as T3 Code
  lists its registry agents beside the native providers). Only the Rust core is built; the iOS and Android
  screens do not show these choices yet.
- `src/chat/chat-command-label*.rs`: a command tool row shows the command, not its shell wrapper, cd prefix or env and sudo (parser and cases from `packages/client-runtime/src/work-log/commandLabel.ts`).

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
