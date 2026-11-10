import { fail, readExact } from "../../contract-reader.ts";
import { PR_STATES, type PrState } from "../git-status-contract.ts";

export type PrStackItem = { number: number; title: string; state: PrState };

/* parent first; absent from servers that predate it */
export type PrStack = { items: PrStackItem[] };

export function readPrStacks(raw: unknown, path: string): PrStack[] {
  if (raw === undefined) {
    return [];
  }

  if (!Array.isArray(raw)) {
    return fail(path, "expected array");
  }

  return raw.map((stack, index) => {
    const at = `${path}[${index}]`;
    const items = readExact(stack, at, ["items"]).list("items");

    return {
      items: items.map((item, place) => {
        const row = readExact(item, `${at}.items[${place}]`, ["number", "title", "state"]);

        return {
          number: row.uint("number"),
          title: row.str("title"),
          state: row.oneOf("state", PR_STATES),
        };
      }),
    };
  });
}
