import type { ApiResult } from "../api/api-result.ts";
import { chatPath, json, queryString, type BlobCall, type HttpCall } from "../api/http-call.ts";
import type { RootId } from "../contract/workspace/folder-files-contract.ts";
import { readMediaLink } from "./media-link-contract.ts";

export type MediaRead = (path: string) => Promise<ApiResult<Blob>>;

export type MediaLinked = { url: string; size: number };

export type MediaLinkRead = (path: string) => Promise<ApiResult<MediaLinked>>;

export type MediaApi = {
  readMedia(conversationId: string, path: string, rootId?: RootId): Promise<ApiResult<Blob>>;
  linkMedia(conversationId: string, path: string, rootId?: RootId): Promise<ApiResult<MediaLinked>>;
};

/* hub peers need the hub's bearer */
export function linkBase(baseUrl: string): string | null {
  return baseUrl === "" || /^https?:\/\//.test(baseUrl) ? baseUrl : null;
}

function mediaQuery(path: string, rootId: RootId | undefined): string {
  return queryString({ path, root_id: rootId ?? null });
}

export function createHttpMediaApi(blob: BlobCall, call: HttpCall, baseUrl: string): MediaApi {
  const base = linkBase(baseUrl);

  return {
    readMedia: (conversationId, path, rootId) =>
      blob(`${chatPath(conversationId, "media")}${mediaQuery(path, rootId)}`),
    linkMedia: async (conversationId, path, rootId) => {
      if (base === null) {
        return { kind: "unknown", reason: "media links do not cross the hub" };
      }

      const route = `${chatPath(conversationId, "media/link")}${mediaQuery(path, rootId)}`;
      const minted = await call("POST", route, json(readMediaLink), {});

      return minted.kind === "ok"
        ? { ...minted, value: { url: `${base}${minted.value.path}`, size: minted.value.size } }
        : minted;
    },
  };
}
