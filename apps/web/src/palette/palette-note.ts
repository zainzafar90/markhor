import { filesNote } from "../files/file-note.ts";
import type { FilesLoad } from "../files/use-folder-files.ts";
import type { ProjectPages } from "../projects/use-projects.ts";
import type { SearchState } from "../search/search-client.ts";
import type { BookmarksLoad } from "../timeline/use-chat-bookmarks.ts";
import type { PaletteMenu } from "./palette-item.ts";
import { isActionsQuery, messageQuery } from "./palette-model.ts";

export type ProjectsLoad =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "partial"; shown: number }
  | { kind: "complete" };

export type ProjectsResult = {
  data?: ProjectPages | undefined;
  isPending: boolean;
  error: Error | null;
};

export function projectsLoad(results: readonly ProjectsResult[]): ProjectsLoad {
  const failed = results.find((result) => result.error !== null);

  if (failed?.error) {
    return { kind: "failed", message: failed.error.message };
  }

  if (results.some((result) => result.isPending)) {
    return { kind: "loading" };
  }

  if (results.some((result) => result.data?.more)) {
    const shown = results.reduce((sum, result) => sum + (result.data?.projects.length ?? 0), 0);

    return { kind: "partial", shown };
  }

  return { kind: "complete" };
}

export type NoteRetry = "messages" | "projects" | "files" | "bookmarks";

export type PaletteNote = { text: string; retry: NoteRetry | null };

export type NoteInput = {
  menu: PaletteMenu;
  query: string;
  empty: boolean;
  messages: SearchState;
  projects: ProjectsLoad;
  files: FilesLoad;
  bookmarks: BookmarksLoad;
};

/* another query's state never answers this one */
function searchFor(state: SearchState, query: string): SearchState | null {
  if (query === "") {
    return null;
  }

  return state.kind === "idle" || state.query !== query ? { kind: "loading", query } : state;
}

function showsProjects(menu: PaletteMenu, query: string): boolean {
  return (
    menu === "new-chat-in" || (menu === "root" && query.trim() !== "" && !isActionsQuery(query))
  );
}

const note = (text: string, retry: PaletteNote["retry"] = null): PaletteNote => ({ text, retry });

function bookmarksNote(load: BookmarksLoad, empty: boolean): PaletteNote | null {
  if (load.kind === "failed") {
    return note(`Couldn't load bookmarks: ${load.message}`, "bookmarks");
  }

  if (load.kind === "loading") {
    return note("Loading bookmarks…");
  }

  return empty ? note("No bookmarks in this chat yet") : null;
}

/* failures first; empty only once every search answered */
export function paletteNote(input: NoteInput): PaletteNote | null {
  if (input.menu === "bookmarks") {
    return bookmarksNote(input.bookmarks, input.empty);
  }

  if (input.menu === "files") {
    const files = filesNote(input.files, input.empty, input.query);

    return files && note(files.text, files.retry ? "files" : null);
  }

  const search = searchFor(input.messages, messageQuery(input.menu, input.query));
  const projects = showsProjects(input.menu, input.query) ? input.projects : null;

  if (search?.kind === "invalid") {
    return note(`Can't search messages: ${search.message}`);
  }

  if (search?.kind === "failed") {
    return note(`Message search failed: ${search.message}`, "messages");
  }

  if (projects?.kind === "failed") {
    return note(`Couldn't load every project: ${projects.message}`, "projects");
  }

  if (search?.kind === "loading") {
    return note("Searching messages…");
  }

  if (projects?.kind === "loading") {
    return note("Loading projects…");
  }

  const shown = projects?.kind === "partial" ? projects.shown : null;

  if (input.empty) {
    return note(
      shown === null ? "Nothing matches" : `Nothing matches in the first ${shown} projects`,
    );
  }

  if (shown !== null) {
    return note(`Searched only the first ${shown} projects`);
  }

  return search?.kind === "results" && search.hits.length === 0 ? note("No message matches") : null;
}
