import { fail, readExact, readUuid } from "../contract/contract-reader.ts";

/* one audio or video file, no bearer needed */
export type MediaLink = {
  environment_id: string;
  path: string;
  size: number;
};

/* becomes a src, so only this shape */
const LINK_PATH = /^\/v1\/media-links\/[0-9a-f]{32}$/;

export function readMediaLink(value: unknown): MediaLink {
  const reply = readExact(value, "media_link", ["environment_id", "path", "size"]);
  const path = reply.str("path");

  if (!LINK_PATH.test(path)) {
    return fail("media_link.path", "expected a /v1/media-links/ path");
  }

  return {
    environment_id: readUuid(reply, "environment_id"),
    path,
    size: reply.uint("size"),
  };
}
