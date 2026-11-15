import { fail, readExact } from "../contract-reader.ts";

export type PageOpenRequest = { path: string };

export type PageLink = {
  link_id: string;
  url: string;
  title: string;
  size: number;
  expires_in_secs: number;
};

export type PageRenewReply = { expires_in_secs: number };

/* becomes a frame src, so only this shape */
const PAGE_URL = /^\/page\/[0-9a-f]{32}$/;

export function readPageOpenRequest(value: unknown): PageOpenRequest {
  return { path: readExact(value, "page_open", ["path"]).str("path") };
}

export function readPageLink(value: unknown): PageLink {
  const reply = readExact(value, "page_link", [
    "link_id",
    "url",
    "title",
    "size",
    "expires_in_secs",
  ]);
  const linkId = reply.str("link_id");
  const url = reply.str("url");

  if (!PAGE_URL.test(url) || url !== `/page/${linkId}`) {
    return fail("page_link.url", "expected /page/ and the link id");
  }

  return {
    link_id: linkId,
    url,
    title: reply.str("title"),
    size: reply.uint("size"),
    expires_in_secs: reply.uint("expires_in_secs"),
  };
}

export function readPageRenewReply(value: unknown): PageRenewReply {
  return {
    expires_in_secs: readExact(value, "page_renew", ["expires_in_secs"]).uint("expires_in_secs"),
  };
}

export type PageLinkReply = PageLink;
export const readPageRenew = readPageRenewReply;
