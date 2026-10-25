import { fail, readExact, readUuid } from "./contract-reader.ts";

/* text is one line, cut around the first match */
export type ProjectSearchHit = { line: number; text: string };

/* more: matches in this file that are not listed */
export type ProjectSearchFile = { path: string; hits: ProjectSearchHit[]; more: number };

export type ProjectSearchResults = {
  environment_id: string;
  root: string;
  query: string;
  files: ProjectSearchFile[];
  /* the listed-match cap stopped the search */
  capped: boolean;
  /* the time or byte cap cut the search short */
  partial: boolean;
};

function readHit(value: unknown, path: string): ProjectSearchHit {
  const hit = readExact(value, path, ["line", "text"]);

  return { line: hit.uint("line"), text: hit.str("text") };
}

function readFile(value: unknown, path: string): ProjectSearchFile {
  const file = readExact(value, path, ["path", "hits", "more"]);

  return {
    path: file.str("path"),
    hits: file.list("hits").map((hit, index) => readHit(hit, `${path}.hits[${index}]`)),
    more: file.uint("more"),
  };
}

export function readProjectSearchResults(value: unknown): ProjectSearchResults {
  const results = readExact(value, "project_search", [
    "environment_id",
    "root",
    "query",
    "files",
    "capped",
    "partial",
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
  };
}
