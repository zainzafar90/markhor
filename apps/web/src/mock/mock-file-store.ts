import type { FileExact, LineEnding } from "../contract/workspace/folder-files-contract.ts";
import type { MockJournal } from "./mock-journal.ts";

/* listings: names after create or rename */
type Held = { texts: Map<string, string>; editsEnabled: boolean; listings: Map<string, string[]> };

const STORES = new WeakMap<MockJournal, Held>();

export function fileStore(journal: MockJournal): Held {
  const held = STORES.get(journal) ?? { texts: new Map(), editsEnabled: true, listings: new Map() };

  STORES.set(journal, held);

  return held;
}

export function storeKey(chatId: string, path: string): string {
  return `${chatId}\u0000${path}`;
}

const SEEDS = [
  0x811c9dc5, 0x01000193, 0x9e3779b1, 0x85ebca6b, 0xc2b2ae35, 0x27d4eb2f, 0x165667b1, 0xd3a2646c,
];

/* not a real SHA-256 */
export function mockHash(text: string): string {
  return SEEDS.map((seed) => {
    let hash = seed;

    for (let at = 0; at < text.length; at += 1) {
      hash = Math.imul(hash ^ text.charCodeAt(at), 0x01000193) >>> 0;
    }

    return hash.toString(16).padStart(8, "0");
  }).join("");
}

function endingOf(text: string): LineEnding {
  return text.includes("\n") ? "lf" : "none";
}

export function mockExact(text: string): FileExact {
  return { hash: mockHash(text), line_ending: endingOf(text), bom: false };
}
