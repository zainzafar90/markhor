import { fail, readExact, readUuid } from "../contract-reader.ts";

/* text is one line, cut at first match */
type ProjectSearchHit = { line: number; text: string };

/* more: unlisted matches; more_capped: a floor, not count */
export type ProjectSearchFile = {
  path: string;
  hits: ProjectSearchHit[];
  more: number;
  more_capped: boolean;
  /* reference folder id; absent: the chat folder */
  root_id?: string;
};

export type ProjectSearchResults = {
  environment_id: string;
  root: string;
  query: string;
  files: ProjectSearchFile[];
  /* the listed-match cap stopped the search */
  capped: boolean;
  partial: boolean;
  /* index still building; a scan answered */
  indexing: boolean;
};

const SEARCH_INDEX_STATES = ["ready", "indexing", "unavailable"] as const;

type SearchIndexState = (typeof SEARCH_INDEX_STATES)[number];

export type ProjectSearchWarm = { environment_id: string; state: SearchIndexState };

function readHit(value: unknown, path: string): ProjectSearchHit {
  const hit = readExact(value, path, ["line", "text"]);

  return { line: hit.uint("line"), text: hit.str("text") };
}

function readFile(value: unknown, path: string): ProjectSearchFile {
  const file = readExact(value, path, ["path", "hits", "more", "more_capped"], ["root_id"]);
  const read: ProjectSearchFile = {
    path: file.str("path"),
    hits: file.list("hits").map((hit, index) => readHit(hit, `${path}.hits[${index}]`)),
    more: file.uint("more"),
    more_capped: file.bool("more_capped"),
  };

  if (file.raw("root_id") !== undefined) {
    read.root_id = file.str("root_id");
  }

  return read;
}

export function readProjectSearchResults(value: unknown): ProjectSearchResults {
  const results = readExact(value, "project_search", [
    "environment_id",
    "root",
    "query",
    "files",
    "capped",
    "partial",
    "indexing",
  ]);
  const files = results
    .list("files")
    .map((file, index) => readFile(file, `project_search.files[${index}]`));

  if (files.some((file) => file.hits.length === 0)) {
    return fail("project_search.files", "a listed file has at least one hit");
  }

  return {
    environment_id: readUuid(results, "environment_id"),
    root: results.str("root"),
    query: results.str("query"),
    files,
    capped: results.bool("capped"),
    partial: results.bool("partial"),
    indexing: results.bool("indexing"),
  };
}

export function readProjectSearchWarm(value: unknown): ProjectSearchWarm {
  const warm = readExact(value, "project_search_warm", ["environment_id", "state"]);

  return {
    environment_id: readUuid(warm, "environment_id"),
    state: warm.oneOf("state", SEARCH_INDEX_STATES),
  };
}
