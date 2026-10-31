import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import { refLabel } from "../file-links/file-link-scan.ts";
import type { SearchView } from "./project-search-store.ts";

export type FlatHit = { key: string; path: string; line: number; text: string };

/* error: a refusal the user can fix by editing the query */
export type Note = { text: string; retry: boolean; error: boolean };

/* the arrow keys walk this list; file headings are not in it */
export function flatHits(results: ProjectSearchResults | null): FlatHit[] {
  return (results?.files ?? []).flatMap((file) =>
    file.hits.map((hit) => ({
      key: `${file.path}:${hit.line}`,
      path: file.path,
      line: hit.line,
      text: hit.text,
    })),
  );
}

/* code ticks keep the composer from reading the colon as markup */
export function insertSnippet(hit: FlatHit): string {
  return `\`${refLabel({ path: hit.path, line: hit.line, endLine: null, column: null })}\``;
}

/* "markhor on vps": the folder and the machine that answered */
export function folderLabel(root: string, machine: string): string {
  const name = root.split("/").filter(Boolean).at(-1) ?? "/";

  return `${name} on ${machine}`;
}

/* atLeast: a file hit its per-file count, so the total is a floor */
/* a quiet hint while the folder is still being indexed */
export function whereLabel(results: ProjectSearchResults | null, machine: string): string {
  if (results === null) {
    return machine;
  }

  const where = folderLabel(results.root, machine);

  return results.indexing ? `${where} · indexing` : where;
}

function plural(count: number, word: string, atLeast = false): string {
  const marked = atLeast ? `${count}+` : String(count);

  return `${marked} ${word}${count === 1 && !atLeast ? "" : "s"}`;
}

export function resultsNote(results: ProjectSearchResults): string {
  const files = results.files.length;

  if (files === 0) {
    return "";
  }

  const listed = results.files.reduce((sum, file) => sum + file.hits.length, 0);
  const total = results.files.reduce((sum, file) => sum + file.hits.length + file.more, 0);
  const early = results.partial ? ". The search stopped early; some files were not searched." : "";

  if (results.capped) {
    return `${listed}+ results, refine the search${early}`;
  }

  const atLeast = results.files.some((file) => file.more_capped);

  return `${plural(total, "result", atLeast)} in ${plural(files, "file")}${early}`;
}

/* one polite line under the list */
export function statusNote(view: SearchView): Note | null {
  const { status, results } = view;

  switch (status.kind) {
    case "idle": {
      return {
        text: "Search the text of every file in this chat's folder.",
        retry: false,
        error: false,
      };
    }
    case "problem":
    case "rejected": {
      return { text: status.message, retry: false, error: true };
    }
    case "offline": {
      return { text: status.message, retry: true, error: false };
    }
    case "searching": {
      if (status.slow) {
        return { text: "Searching…", retry: false, error: false };
      }

      break;
    }
    case "waiting":
    case "ready": {
      break;
    }
  }

  if (results === null) {
    return null;
  }

  if (results.files.length === 0 && status.kind === "ready") {
    return { text: `No matches for “${results.query}”.`, retry: false, error: false };
  }

  return { text: resultsNote(results), retry: false, error: false };
}
