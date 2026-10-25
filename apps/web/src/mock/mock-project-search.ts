import type { ApiResult } from "../api/zenro-api.ts";
import type { ProjectSearchFile } from "../contract/project-search-contract.ts";
import { splitMatches } from "../project-search/project-search-highlight.ts";
import type { ProjectSearchApi } from "../project-search/project-search-api.ts";
import {
  isSearchable,
  queryProblem,
  type ParsedQuery,
} from "../project-search/project-search-query.ts";
import { mockFolderFiles, sample } from "./mock-files.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection } from "./mock-reply.ts";

type Run = <T>(run: () => ApiResult<T>) => Promise<ApiResult<T>>;

/* the server's caps */
const PER_FILE = 20;
const MAX_SHOWN = 500;
const MAX_COUNT = 200;

function fileHits(path: string, query: ParsedQuery): { line: number; text: string }[] {
  return sample(path)
    .split("\n")
    .flatMap((text, at) =>
      text !== "" && splitMatches(text, query).some((span) => span.match)
        ? [{ line: at + 1, text: text.trim() }]
        : [],
    );
}

function patternProblem(query: ParsedQuery): string | null {
  if (!query.regex) {
    return null;
  }

  try {
    RegExp(query.text);

    return null;
  } catch {
    return "the pattern does not compile";
  }
}

function inFolder(path: string, within: string | null): boolean {
  return within === null || path === within || path.startsWith(`${within.replace(/\/$/, "")}/`);
}

export function mockProjectSearchApi(journal: MockJournal, read: Run): ProjectSearchApi {
  return {
    warmProjectSearch: () =>
      read(() => ok(200, { environment_id: journal.environmentId, state: "ready" })),
    searchProject: (chatId, query) =>
      read(() => {
        const chat = journal.conversations.get(chatId);

        if (!chat) {
          return rejection(journal, "not_found", "conversation not found");
        }

        if (!isSearchable(query)) {
          return rejection(
            journal,
            "invalid",
            queryProblem(query) ?? "type something to search for",
          );
        }

        const broken = patternProblem(query);

        if (broken !== null) {
          return rejection(journal, "invalid", `invalid regular expression: ${broken}`);
        }

        let shown = 0;
        let capped = false;
        const files: ProjectSearchFile[] = [];

        for (const path of mockFolderFiles(chat.projectId !== null)) {
          const found = inFolder(path, query.within) ? fileHits(path, query) : [];
          const hits = found.slice(0, Math.min(PER_FILE, MAX_SHOWN - shown));

          capped = capped || (hits.length < Math.min(found.length, PER_FILE) && found.length > 0);

          if (hits.length > 0) {
            shown += hits.length;
            files.push({
              path,
              hits,
              more: found.length - hits.length,
              more_capped: found.length >= MAX_COUNT,
            });
          }
        }

        return ok(200, {
          environment_id: journal.environmentId,
          root: chat.cwd,
          query: query.text,
          files,
          capped,
          partial: false,
          indexing: false,
        });
      }),
  };
}
