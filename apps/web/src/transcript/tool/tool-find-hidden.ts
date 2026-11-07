import { countMatches } from "../../find/find-match.ts";
import { searchableText } from "../../find/find-local.ts";
import type { Block } from "../../contract/run/block-contract.ts";

/* rich detail may omit indexed text */
export function hiddenFindHit(block: Block, drawn: string, pattern: RegExp | null): boolean {
  const indexed = searchableText(block);

  return indexed !== null && countMatches(indexed, pattern) > countMatches(drawn, pattern);
}

/* plain detail repeats output the rich one drew */
export function plainShowsOutput(output: string | null, outputDrawn: boolean): boolean {
  return output !== null && !outputDrawn;
}
