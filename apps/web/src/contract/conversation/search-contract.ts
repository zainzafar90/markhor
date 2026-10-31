import { readExact, readUuid } from "../contract-reader.ts";

export const SEARCH_HIT_KINDS = ["user_text", "assistant_text", "tool"] as const;

export type SearchHitKind = (typeof SEARCH_HIT_KINDS)[number];

export type SearchHit = {
  conversation_id: string;
  block_id: string;
  ordinal: number;
  kind: SearchHitKind;
  snippet: string;
};

export type SearchResults = {
  environment_id: string;
  query: string;
  hits: SearchHit[];
};

function readHit(value: unknown, path: string): SearchHit {
  const hit = readExact(value, path, ["conversation_id", "block_id", "ordinal", "kind", "snippet"]);

  return {
    conversation_id: readUuid(hit, "conversation_id"),
    block_id: hit.str("block_id"),
    ordinal: hit.uint("ordinal"),
    kind: hit.oneOf("kind", SEARCH_HIT_KINDS),
    snippet: hit.str("snippet"),
  };
}

export function readSearchResults(value: unknown): SearchResults {
  const results = readExact(value, "search", ["environment_id", "query", "hits"]);

  return {
    environment_id: readUuid(results, "environment_id"),
    query: results.str("query"),
    hits: results.list("hits").map((item, index) => readHit(item, `search.hits[${index}]`)),
  };
}
