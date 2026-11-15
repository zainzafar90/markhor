import type { ApiResult } from "../../api/api-result.ts";
import type { PageLink, PagesApi } from "../../agent-pages/link/page-api.ts";
import type { MockJournal } from "../mock-journal.ts";
import { ok, rejection, type Run } from "../mock-reply.ts";
import { MOCK_PAGE_HTML } from "./mock-page-html.ts";

const LIFETIME_SECS = 600;

const MISSING_PAGE = /gone\.html?$/;

/* blob urls; real sandbox attributes */
function blobUrl(): string {
  return URL.createObjectURL(new Blob([MOCK_PAGE_HTML], { type: "text/html" }));
}

export function mockPagesApi(journal: MockJournal, read: Run): PagesApi {
  return {
    openPage: (_conversationId, path) =>
      read((): ApiResult<PageLink> => {
        if (MISSING_PAGE.test(path)) {
          return rejection(journal, "path_not_found", "no page at that path");
        }

        const url = blobUrl();

        return ok(200, {
          linkId: `mock${path.length}${Date.now()}`,
          playUrl: url,
          stillUrl: url,
          title: "Orbit toy",
          size: MOCK_PAGE_HTML.length,
          expiresInSecs: LIFETIME_SECS,
        });
      }),
    renewPage: () => read(() => ok(200, LIFETIME_SECS)),
  };
}
