import type { Block } from "../../contract/run/block-contract.ts";
import { isTurnPrompt } from "../../steer/steer-status.ts";

/* consecutive blocks one rewind folded away */
export type RewoundSpan = {
  key: string;
  rewindId: string;
  ids: readonly string[];
  /* user turns among them; steers are not turns */
  turns: number;
};

/* every folded block id, to the span it belongs to */
export type RewoundSpans = ReadonlyMap<string, RewoundSpan>;

export const NO_SPANS: RewoundSpans = new Map();

function turnsIn(blocks: readonly Block[]): number {
  return blocks.filter((block) => block.kind === "user_text" && isTurnPrompt(block)).length;
}

export function rewoundSpans(
  order: readonly string[],
  get: (blockId: string) => Block | undefined,
  folded: ReadonlySet<string>,
): RewoundSpans {
  const spans = new Map<string, RewoundSpan>();
  let run: Block[] = [];

  function close(): void {
    const first = run[0];

    if (first?.rewound !== undefined) {
      const ids = run.map((block) => block.block_id);
      const span = { key: `rewound:${first.block_id}`, rewindId: first.rewound, ids };

      ids.forEach((id) => spans.set(id, { ...span, turns: turnsIn(run) }));
    }

    run = [];
  }

  for (const id of order) {
    const block = folded.has(id) ? get(id) : undefined;

    if (block?.rewound === undefined) {
      close();
      continue;
    }

    if (run[0]?.rewound !== block.rewound) {
      close();
    }

    run.push(block);
  }

  close();

  return spans;
}
