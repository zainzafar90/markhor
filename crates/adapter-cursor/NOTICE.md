# Notice

No code is copied into this crate. Two MIT-licensed projects were read to choose the approach and to
cross-check behaviour, and their findings are credited here.

- comet (Zeron), `crates/harness/src/cursor/`: Copyright (c) 2026 Wing, MIT License. It drives Cursor through
  `@cursor/sdk` and records that `cursor-agent`'s print mode is permission-free, that the SDK's login is
  separate from `cursor-agent login`, and the binary locations (`~/.local/bin/cursor-agent`,
  `~/.cursor/bin/cursor-agent`). The tool names `shell` and `read` follow its `decode_tool`.
- T3 Code, `packages/provider-cursor/` and `README.md`: Copyright (c) 2026 T3 Tools Inc., MIT License. It also
  drives the SDK, and tells users to install the Cursor CLI and run `agent login`. That is the source of the
  `agent` install name this crate accepts after `cursor-agent`.

```
MIT License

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

The Cursor mark used in the apps is path data from comet `crates/ui/assets/icons/cursor-mark.svg`
(see `apps/web/NOTICE.md`). It remains a trademark of Anysphere.
