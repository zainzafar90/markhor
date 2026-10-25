import { fail, readExact, readUuid } from "./contract-reader.ts";

/* counts[i] matches sit in ordinals[i]; oldest first */
export type ChatFindResults = {
  environment_id: string;
  query: string;
  ordinals: number[];
  counts: number[];
  newest_ordinal: number;
  truncated: boolean;
};

function readUints(items: unknown[], path: string): number[] {
  return items.map((item, index) => {
    if (typeof item !== "number" || !Number.isSafeInteger(item) || item < 0) {
      return fail(`${path}[${index}]`, "expected unsigned integer");
    }

    return item;
  });
}

export function readChatFindResults(value: unknown): ChatFindResults {
  const results = readExact(value, "find", [
    "environment_id",
    "query",
    "ordinals",
    "counts",
    "newest_ordinal",
    "truncated",
  ]);
  const ordinals = readUints(results.list("ordinals"), "find.ordinals");
  const counts = readUints(results.list("counts"), "find.counts");

  if (ordinals.length !== counts.length) {
    return fail("find.counts", "must pair with ordinals");
  }

  return {
    environment_id: readUuid(results, "environment_id"),
    query: results.str("query"),
    ordinals,
    counts,
    newest_ordinal: results.uint("newest_ordinal"),
    truncated: results.bool("truncated"),
  };
}
