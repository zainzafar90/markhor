import assert from "node:assert/strict";
import { test } from "node:test";

import { createMarkdownClient, STREAM_THROTTLE_MS } from "../parse/markdown-client.ts";
import type { ParseInput } from "../parse/markdown-protocol.ts";
import type { MdDocument } from "../parse/markdown-tree.ts";
import type { ParseOutcome } from "../parse/markdown-worker-link.ts";

function docFor(text: string): MdDocument {
  return {
    blocks: [{ kind: "paragraph", children: [{ kind: "text", text }] }],
    omitted: 0,
    fence: null,
  };
}

test("flipping the single-dollar setting shows the re-parsed tree for unchanged text", (context) => {
  context.mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const calls: Array<ParseInput & { done(outcome: ParseOutcome): void }> = [];
  const client = createMarkdownClient({
    link: { parse: (input, done) => calls.push({ ...input, done }), restarts: () => 0 },
  });
  const shown: Array<boolean | undefined> = [];
  const deliver = (parsed: ParseInput): void => {
    shown.push(parsed.singleDollar);
  };

  client.render("slot", { text: "so $x$", streaming: false }, deliver);
  calls[0]?.done({ kind: "parsed", doc: docFor("so $x$"), bytes: 10 });
  client.render("slot", { text: "so $x$", streaming: false, singleDollar: true }, deliver);
  context.mock.timers.tick(STREAM_THROTTLE_MS);
  calls[1]?.done({ kind: "parsed", doc: docFor("so $x$"), bytes: 10 });

  assert.deepEqual(shown, [undefined, true]);
});
