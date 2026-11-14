import type { ApiResult } from "../../api/api-result.ts";
import { chatPath, json, type HttpCall } from "../../api/http-call.ts";
import { readPageLink, readPageRenew } from "../../contract/page/page-link-contract.ts";
import { linkBase } from "../../media/media-api.ts";

/* urls are absolute: the frame loads them cross-origin */
export type PageLink = {
  linkId: string;
  playUrl: string;
  stillUrl: string;
  title: string;
  size: number;
  expiresInSecs: number;
};

export type PagesApi = {
  openPage(conversationId: string, path: string): Promise<ApiResult<PageLink>>;
  renewPage(linkId: string): Promise<ApiResult<number>>;
};

export function createHttpPagesApi(call: HttpCall, baseUrl: string): PagesApi {
  const base = linkBase(baseUrl);

  return {
    openPage: async (conversationId, path) => {
      if (base === null) {
        return { kind: "unknown", reason: "pages do not cross the hub" };
      }

      const opened = await call("POST", chatPath(conversationId, "pages"), json(readPageLink), {
        path,
      });

      if (opened.kind !== "ok") {
        return opened;
      }

      const { link_id, url, title, size, expires_in_secs } = opened.value;

      return {
        ...opened,
        value: {
          linkId: link_id,
          playUrl: `${base}${url}`,
          stillUrl: `${base}${url}?still=1`,
          title,
          size,
          expiresInSecs: expires_in_secs,
        },
      };
    },
    renewPage: async (linkId) => {
      const route = `/v1/pages/${encodeURIComponent(linkId)}/renew`;
      const renewed = await call("POST", route, json(readPageRenew), {});

      return renewed.kind === "ok" ? { ...renewed, value: renewed.value.expires_in_secs } : renewed;
    },
  };
}
