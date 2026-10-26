import { readShareExport, readShareRequest } from "./share-contract.ts";

export const SHARE_READERS: Record<string, (value: unknown) => unknown> = {
  "share-request.json": readShareRequest,
  "share-request-range.json": readShareRequest,
  "reply-share-markdown.json": readShareExport,
  "reply-share-items.json": readShareExport,
};

/* a request may leave out either end of the range */
export const SHARE_OPTIONAL: Record<string, readonly string[]> = {
  "share-request.json": ["from_ordinal", "to_ordinal"],
  "share-request-range.json": ["from_ordinal", "to_ordinal"],
};
