import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";

import { NoticeRow } from "./notice-row.ts";

function markup(blockId: string, text: string): string {
  return renderToStaticMarkup(
    createElement(NoticeRow, {
      block: {
        block_id: blockId,
        ordinal: 1,
        command_id: null,
        run_id: null,
        kind: "notice",
        text,
      },
    }),
  );
}

test("folder notices render as timeline dividers with both paths", () => {
  assert.equal(
    markup("folder:34", "Moved from /repo/worktree to /repo"),
    '<p class="folder-divider" role="note">Moved from /repo/worktree to /repo</p>',
  );
});

test("ordinary notices keep their status semantics", () => {
  assert.equal(markup("notice:34", "Waiting"), '<p class="run-notice" role="status">Waiting</p>');
});

test("folder paths containing markup remain escaped text", () => {
  assert.equal(
    markup("folder:35", "Moved from /repo/<script> to /repo/&"),
    '<p class="folder-divider" role="note">Moved from /repo/&lt;script&gt; to /repo/&amp;</p>',
  );
});
