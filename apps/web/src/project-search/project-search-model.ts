import type { ProjectSearchResults } from "../contract/workspace/project-search-contract.ts";
import { mentionPath } from "../files/file-actions.ts";
import { refLabel } from "../file-links/file-link-scan.ts";
import type { WorkspaceIndex } from "../shell/use-workspace-index.ts";
import type { SearchView } from "./project-search-store.ts";

export type FlatHit = {
  key: string;
  path: string;
  line: number;
  text: string;
  /* reference folder id; absent: the chat folder */
  rootId?: string;
};

/* error: refusal fixable by editing the query */
export type Note = { text: string; retry: boolean; error: boolean };

/* arrow keys walk this list; headings excluded */
export function flatHits(results: ProjectSearchResults | null): FlatHit[] {
  return (results?.files ?? []).flatMap((file) =>
    file.hits.map((hit) => ({
      key: `${file.root_id ?? ""}:${file.path}:${hit.line}`,
      path: file.path,
      line: hit.line,
      text: hit.text,
      ...(file.root_id === undefined ? {} : { rootId: file.root_id }),
    })),
  );
}

/* code ticks stop colon reading as markup */
export function insertSnippet(hit: FlatHit, root: string | null): string | null {
  const rootId = hit.rootId ?? null;

  if (rootId !== null && root === null) {
    return null;
  }

  const path = mentionPath(root, rootId, hit.path);

  return `\`${refLabel({ path, line: hit.line, endLine: null, column: null })}\``;
}

/* worktree folders are id-named; use project and branch */
export function searchScope(index: WorkspaceIndex, envKey: string, chatId: string): string | null {
  const summary = index.chat(chatId)?.summary;
  const project = summary?.project_id ? index.project(envKey, summary.project_id) : null;
  const worktree = summary?.worktree_id ? index.worktree(envKey, summary.worktree_id) : null;

  if (project === null) {
    return null;
  }

  return worktree === null ? project.name : `${project.name} · ${worktree.branch}`;
}

export function folderLabel(root: string, machine: string, scope: string | null = null): string {
  const name = scope ?? root.split("/").filter(Boolean).at(-1) ?? "/";

  return `${name} on ${machine}`;
}

/* atLeast: per-file cap hit; total is a floor */
export function whereLabel(
  results: ProjectSearchResults | null,
  machine: string,
  scope: string | null = null,
): string {
  if (results === null) {
    return machine;
  }

  const where = folderLabel(results.root, machine, scope);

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

  if (results.files.length === 0 && status.kind === "ready" && results.partial) {
    return { text: "The search was interrupted before it finished.", retry: true, error: false };
  }

  if (results.files.length === 0 && status.kind === "ready") {
    return { text: `No matches for “${results.query}”.`, retry: false, error: false };
  }

  return { text: resultsNote(results), retry: false, error: false };
}
