import { fail, readExact, readTag, readUuid, type Reader } from "../contract-reader.ts";

export type ShareFormat = "markdown" | "html";

export const SHARE_FORMATS: readonly ShareFormat[] = ["markdown", "html"];

export type ShareInclude = {
  tools: boolean;
  tool_output: boolean;
  thinking: boolean;
  images: boolean;
  bookmarks: boolean;
};

/* turns are named by their user message's ordinal */
export type ShareRequest = {
  format: ShareFormat;
  from_ordinal?: number;
  to_ordinal?: number;
  include: ShareInclude;
  utc_offset_minutes: number;
  /* true: only the first turns come back */
  preview: boolean;
};

export type ShareItem =
  | { kind: "user"; time: string | null; text: string; starred: boolean; attachments: string[] }
  | { kind: "agent"; agent: string; model: string }
  | { kind: "reply"; text: string }
  | { kind: "tool"; line: string; output: string | null }
  | { kind: "thinking"; text: string }
  | { kind: "notice"; text: string };

export type ShareBody = { kind: "markdown"; text: string } | { kind: "items"; items: ShareItem[] };

export type ShareExport = {
  environment_id: string;
  title: string;
  body: ShareBody;
  /* values replaced by [redacted] in the whole range */
  hidden: number;
  turns: number;
  shown_turns: number;
  /* Markdown size of the whole range */
  bytes: number;
};

const INCLUDE_KEYS = ["tools", "tool_output", "thinking", "images", "bookmarks"] as const;

function readInclude(value: unknown): ShareInclude {
  const include = readExact(value, "share.include", INCLUDE_KEYS);

  return {
    tools: include.bool("tools"),
    tool_output: include.bool("tool_output"),
    thinking: include.bool("thinking"),
    images: include.bool("images"),
    bookmarks: include.bool("bookmarks"),
  };
}

function readOffset(request: Reader): number {
  const minutes = request.raw("utc_offset_minutes");

  if (typeof minutes !== "number" || !Number.isInteger(minutes)) {
    return fail("share.utc_offset_minutes", "expected integer");
  }

  return minutes;
}

function readOptionalOrdinal(request: Reader, key: "from_ordinal" | "to_ordinal"): number | null {
  return request.raw(key) === undefined ? null : request.uint(key);
}

export function readShareRequest(value: unknown): ShareRequest {
  const request = readExact(
    value,
    "share",
    ["format", "include", "utc_offset_minutes", "preview"],
    ["from_ordinal", "to_ordinal"],
  );
  const from = readOptionalOrdinal(request, "from_ordinal");
  const to = readOptionalOrdinal(request, "to_ordinal");

  return {
    format: request.oneOf("format", SHARE_FORMATS),
    ...(from !== null && { from_ordinal: from }),
    ...(to !== null && { to_ordinal: to }),
    include: readInclude(request.raw("include")),
    utc_offset_minutes: readOffset(request),
    preview: request.bool("preview"),
  };
}

function readStrings(items: unknown[], path: string): string[] {
  return items.map((item, index) => {
    if (typeof item !== "string") {
      return fail(`${path}[${index}]`, "expected string");
    }

    return item;
  });
}

function readItem(value: unknown, path: string): ShareItem {
  const kind = readTag(value, path, "kind");

  switch (kind) {
    case "user": {
      const item = readExact(value, path, ["kind", "time", "text", "starred", "attachments"]);

      return {
        kind,
        time: item.nullableStr("time"),
        text: item.str("text"),
        starred: item.bool("starred"),
        attachments: readStrings(item.list("attachments"), `${path}.attachments`),
      };
    }
    case "agent": {
      const item = readExact(value, path, ["kind", "agent", "model"]);

      return { kind, agent: item.str("agent"), model: item.str("model") };
    }
    case "reply":
    case "thinking":
    case "notice": {
      return { kind, text: readExact(value, path, ["kind", "text"]).str("text") };
    }
    case "tool": {
      const item = readExact(value, path, ["kind", "line", "output"]);

      return { kind, line: item.str("line"), output: item.nullableStr("output") };
    }
    default: {
      return fail(`${path}.kind`, `unknown kind "${kind}"`);
    }
  }
}

function readBody(value: unknown): ShareBody {
  const kind = readTag(value, "share.body", "kind");

  if (kind === "markdown") {
    return { kind, text: readExact(value, "share.body", ["kind", "text"]).str("text") };
  }

  if (kind === "items") {
    const body = readExact(value, "share.body", ["kind", "items"]);

    return {
      kind,
      items: body.list("items").map((item, index) => readItem(item, `share.body.items[${index}]`)),
    };
  }

  return fail("share.body.kind", `unknown kind "${kind}"`);
}

export function readShareExport(value: unknown): ShareExport {
  const share = readExact(value, "share", [
    "environment_id",
    "title",
    "body",
    "hidden",
    "turns",
    "shown_turns",
    "bytes",
  ]);

  return {
    environment_id: readUuid(share, "environment_id"),
    title: share.str("title"),
    body: readBody(share.raw("body")),
    hidden: share.uint("hidden"),
    turns: share.uint("turns"),
    shown_turns: share.uint("shown_turns"),
    bytes: share.uint("bytes"),
  };
}
