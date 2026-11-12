import assert from "node:assert/strict";
import { test } from "node:test";

import { parseMarkdown } from "../parse/markdown-parse.ts";
import { answerParseRequest, type ParseInput } from "../parse/markdown-protocol.ts";
import type { MdDocument } from "../parse/markdown-tree.ts";
import type { ParseOutcome, WorkerLink } from "../parse/markdown-worker-link.ts";
import { createTailLink } from "./markdown-tail-link.ts";
import { CORPUS, generated } from "./markdown-tail-corpus.ts";

type Sent = { chars: number; tail: boolean };

/* the real worker answer, cloned like postMessage */
function workerLink(sent: Sent[]): WorkerLink {
  return {
    restarts: () => 0,
    parse(input, done, hint) {
      sent.push({ chars: input.text.length, tail: hint?.base !== undefined });

      const response = structuredClone(
        answerParseRequest({
          id: 1,
          ...input,
          ...(hint?.base !== undefined && { base: hint.base }),
        }),
      );

      done(
        response.kind === "parsed"
          ? {
              kind: "parsed",
              doc: response.doc,
              bytes: response.bytes,
              ...(response.freeze !== undefined && { freeze: response.freeze }),
            }
          : { kind: "failed", message: response.message },
      );
    },
  };
}

function parsedAt(link: WorkerLink, input: ParseInput): MdDocument {
  let doc: MdDocument | null = null;

  link.parse(
    input,
    (outcome: ParseOutcome) => {
      assert.equal(outcome.kind, "parsed");
      doc = outcome.kind === "parsed" ? outcome.doc : null;
    },
    { key: "slot" },
  );
  assert.ok(doc);

  return doc;
}

function chunkSizes(seed: number, widest: number): () => number {
  let state = seed;

  return () => {
    state = (Math.imul(state, 1103515245) + 12345) >>> 0;

    return 1 + ((state >>> 16) % widest);
  };
}

function streamAndCompare(source: string, singleDollar: boolean, seed: number, widest = 9): Sent[] {
  const sent: Sent[] = [];
  const link = createTailLink(workerLink(sent));
  const next = chunkSizes(seed, widest);
  let end = 0;

  while (end < source.length) {
    end = Math.min(source.length, end + next());

    const text = source.slice(0, end);
    const input: ParseInput = singleDollar
      ? { text, streaming: true, singleDollar }
      : { text, streaming: true };

    assert.deepEqual(
      parsedAt(link, input),
      parseMarkdown(text, true, { singleDollar }),
      `streamed prefix of ${end} chars: ${JSON.stringify(text.slice(-60))}`,
    );
  }

  const done = parsedAt(link, { text: source, streaming: false });

  assert.deepEqual(done, parseMarkdown(source, false));

  return sent;
}

test("streamed tails equal a full parse at every step", () => {
  CORPUS.forEach((source, index) => {
    streamAndCompare(source, false, index + 1);
    streamAndCompare(source, true, index + 101);
  });
});

test("generated documents equal a full parse at every step", () => {
  for (let seed = 1; seed <= 60; seed += 1) {
    streamAndCompare(generated(seed), seed % 3 === 0, seed, [9, 40, 300][seed % 3]);
  }
});

test("long plain streams parse only the tail", () => {
  const source = Array.from({ length: 60 }, (_, index) => `Paragraph ${index} with **text**.`).join(
    "\n\n",
  );
  const sent = streamAndCompare(source, false, 7);
  const tails = sent.filter((one) => one.tail && one.chars < source.length / 2);

  assert.ok(tails.length > sent.length / 2, "most late parses see a short tail");
});

test("finished blocks keep their identity", () => {
  const link = createTailLink(workerLink([]));
  const first = "One.\n\nTwo.\n\nThree";
  const before = parsedAt(link, { text: first, streaming: true });
  const after = parsedAt(link, { text: `${first} more\n\nFour`, streaming: true });

  assert.equal(after.blocks[0], before.blocks[0]);
  assert.equal(after.blocks[1], before.blocks[1]);
});

test("math spans past the document cap match a full parse", () => {
  const source = Array.from({ length: 1_050 }, (_, index) => `Formula $$x_${index}$$ here.`).join(
    "\n\n",
  );

  streamAndCompare(source, false, 3, 700);
});
