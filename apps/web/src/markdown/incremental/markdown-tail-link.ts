import { MAX_SOURCE_CHARS } from "../parse/markdown-limits.ts";
import type { ParseInput } from "../parse/markdown-protocol.ts";
import type { MdBlock } from "../parse/markdown-tree.ts";
import type { WorkerLink } from "../parse/markdown-worker-link.ts";
import { isCoupled } from "./markdown-tail-guard.ts";
import type { Freeze, TailBase } from "./markdown-tail-types.ts";

/* blocks above the tail, kept across parses */
type Frozen = {
  prefix: string;
  singleDollar: boolean;
  blocks: MdBlock[];
  bytes: number;
  base: TailBase;
};

const NOTHING: TailBase = { fence: null, spans: 0 };

function isUsable(frozen: Frozen, input: ParseInput): boolean {
  return (
    frozen.singleDollar === (input.singleDollar === true) && input.text.startsWith(frozen.prefix)
  );
}

function grown(
  input: ParseInput,
  frozen: Frozen | undefined,
  blocks: MdBlock[],
  bytes: number,
  freeze: Freeze,
): Frozen {
  const offset = (frozen?.prefix.length ?? 0) + freeze.offset;
  const share = Math.round((bytes * freeze.nodes) / Math.max(blocks.length, 1));

  return {
    prefix: input.text.slice(0, offset),
    singleDollar: input.singleDollar === true,
    blocks: [...(frozen?.blocks ?? []), ...blocks.slice(0, freeze.nodes)],
    bytes: (frozen?.bytes ?? 0) + share,
    base: { fence: freeze.fence, spans: (frozen?.base.spans ?? 0) + freeze.spans },
  };
}

/* streams parse only text after frozen blocks */
export function createTailLink(link: WorkerLink): WorkerLink {
  const states = new Map<string, Frozen>();

  function keep(key: string, next: Frozen): void {
    if (next.prefix.length > (states.get(key)?.prefix.length ?? 0)) {
      states.set(key, next);
    }
  }

  return {
    restarts: link.restarts,
    parse(input, done, hint) {
      const key = hint?.key;

      if (key === undefined || !input.streaming || input.text.length > MAX_SOURCE_CHARS) {
        link.parse(input, done);
        return;
      }

      const known = states.get(key);
      const frozen = known !== undefined && isUsable(known, input) ? known : undefined;
      const tail = input.text.slice(frozen?.prefix.length ?? 0);

      if (known !== undefined && frozen === undefined) {
        states.delete(key);
      }

      if (isCoupled(tail)) {
        states.delete(key);
        link.parse(input, done);
        return;
      }

      link.parse(
        { ...input, text: tail },
        (outcome) => {
          if (outcome.kind === "failed") {
            done(outcome);
            return;
          }

          const { doc, bytes, freeze } = outcome;
          const blocks = [...(frozen?.blocks ?? []), ...doc.blocks];

          if (freeze !== undefined && doc.blocks.length >= freeze.nodes) {
            keep(key, grown(input, frozen, doc.blocks, bytes, freeze));
          }

          done({
            kind: "parsed",
            doc: { ...doc, blocks },
            bytes: bytes + (frozen?.bytes ?? 0),
          });
        },
        { base: frozen?.base ?? NOTHING },
      );
    },
    forget: (key) => {
      states.delete(key);
    },
  };
}
