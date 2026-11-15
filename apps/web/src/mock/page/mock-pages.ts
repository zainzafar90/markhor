import type { ApiResult } from "../../api/api-result.ts";
import type { PageLink, PagesApi } from "../../agent-pages/link/page-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection, type Run } from "../mock-reply.ts";
import { MOCK_PAGE_HTML } from "./mock-page-html.ts";

const LIFETIME_SECS = 600;

const MISSING_PAGE = /gone\.html?$/;

/* demo/pulse-counter.html reads "Pulse counter" */
function titleOf(path: string): string {
  const stem = (path.split("/").at(-1) ?? path).replace(/\.html?$/i, "").replaceAll("-", " ");

  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/* blob urls; real sandbox attributes */
function blobUrl(title: string): string {
  const html = MOCK_PAGE_HTML.replaceAll("Orbit toy", title);

  return URL.createObjectURL(new Blob([html], { type: "text/html" }));
}

export function mockPagesApi(journal: MockJournal, read: Run): PagesApi {
  return {
    openPage: (_conversationId, path) =>
      read((): ApiResult<PageLink> => {
        if (MISSING_PAGE.test(path)) {
          return rejection(journal, "path_not_found", "no page at that path");
        }

        const title = titleOf(path);
        const url = blobUrl(title);

        return ok(200, {
          linkId: `mock${path.length}${Date.now()}`,
          playUrl: url,
          stillUrl: url,
          title,
          size: MOCK_PAGE_HTML.length,
          expiresInSecs: LIFETIME_SECS,
        });
      }),
    renewPage: () => read(() => ok(200, LIFETIME_SECS)),
  };
}
