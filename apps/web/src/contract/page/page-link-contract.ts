import { fail, readExact } from "../contract-reader.ts";

/* one agent-built page, minted for one file */
export type PageLinkReply = {
  link_id: string;
  url: string;
  title: string;
  size: number;
  expires_in_secs: number;
};

export type PageRenewReply = { expires_in_secs: number };

const LINK_ID = /^[A-Za-z0-9_-]{16,128}$/;

export function readPageLink(value: unknown): PageLinkReply {
  const reply = readExact(value, "page_link", [
    "link_id",
    "url",
    "title",
    "size",
    "expires_in_secs",
  ]);
  const linkId = reply.str("link_id");
  const url = reply.str("url");

  /* becomes an iframe src, so only this shape */
  if (!LINK_ID.test(linkId) || url !== `/page/${linkId}`) {
    return fail("page_link.url", "expected /page/<link_id>");
  }

  return {
    link_id: linkId,
    url,
    title: reply.str("title"),
    size: reply.uint("size"),
    expires_in_secs: reply.uint("expires_in_secs"),
  };
}

export function readPageRenew(value: unknown): PageRenewReply {
  const reply = readExact(value, "page_renew", ["expires_in_secs"]);

  return { expires_in_secs: reply.uint("expires_in_secs") };
}
