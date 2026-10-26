import { fail, readExact, readTag, readUuid } from "./contract-reader.ts";
import { PR_SIDES, type PrSide } from "./pull-request-conversation-contract.ts";
import { readParts, type PrPart } from "./pull-request-facts-contract.ts";

export const PR_VERDICTS = ["comment", "approve", "request_changes"] as const;

export type PrVerdict = (typeof PR_VERDICTS)[number];

/* a pending comment on a line of the diff the user read */
export type PrLineComment = {
  path: string;
  line: number;
  start_line: number | null;
  side: PrSide;
  body: string;
};

/* bodies go to gh on stdin; no write is ever retried by the server */
export type PrWrite =
  | { kind: "comment"; body: string }
  | { kind: "reply"; thread_id: string; body: string }
  | { kind: "resolve"; thread_id: string; resolved: boolean }
  | {
      kind: "review";
      verdict: PrVerdict;
      summary: string | null;
      comments: PrLineComment[];
    }
  | { kind: "ready"; ready: boolean }
  | { kind: "edit"; title: string | null; body: string | null }
  | { kind: "rerun" }
  | { kind: "open"; open: boolean };

/* number and head are the ones the user read; a moved head is pr_head_moved */
export type PrWriteRequest = { number: number; head: string; write: PrWrite };

/* head is the host's head after the write; changed is what was re-read */
export type PrWriteReply = {
  environment_id: string;
  number: number;
  head: string;
  changed: PrPart[];
};

export function readPrLineComment(value: unknown, path: string): PrLineComment {
  const comment = readExact(value, path, ["path", "line", "start_line", "side", "body"]);

  return {
    path: comment.str("path"),
    line: comment.uint("line"),
    start_line: comment.nullableUint("start_line"),
    side: comment.oneOf("side", PR_SIDES),
    body: comment.str("body"),
  };
}

function readWrite(value: unknown, path: string): PrWrite {
  const kind = readTag(value, path, "kind");
  const only = (keys: readonly string[]) => readExact(value, path, ["kind", ...keys]);

  switch (kind) {
    case "comment": {
      return { kind, body: only(["body"]).str("body") };
    }
    case "reply": {
      const reply = only(["thread_id", "body"]);

      return { kind, thread_id: reply.str("thread_id"), body: reply.str("body") };
    }
    case "resolve": {
      const resolve = only(["thread_id", "resolved"]);

      return { kind, thread_id: resolve.str("thread_id"), resolved: resolve.bool("resolved") };
    }
    case "review": {
      const review = only(["verdict", "summary", "comments"]);

      return {
        kind,
        verdict: review.oneOf("verdict", PR_VERDICTS),
        summary: review.nullableStr("summary"),
        comments: review
          .list("comments")
          .map((item, index) => readPrLineComment(item, `${path}.comments[${index}]`)),
      };
    }
    case "ready": {
      return { kind, ready: only(["ready"]).bool("ready") };
    }
    case "edit": {
      const edit = only(["title", "body"]);

      return { kind, title: edit.nullableStr("title"), body: edit.nullableStr("body") };
    }
    case "rerun": {
      only([]);

      return { kind };
    }
    case "open": {
      return { kind, open: only(["open"]).bool("open") };
    }
    default: {
      return fail(`${path}.kind`, `unknown PR write "${kind}"`);
    }
  }
}

export function readPrWriteRequest(value: unknown): PrWriteRequest {
  const request = readExact(value, "pr_write", ["number", "head", "write"]);

  return {
    number: request.uint("number"),
    head: request.str("head"),
    write: readWrite(request.raw("write"), "pr_write.write"),
  };
}

export function readPrWriteReply(value: unknown): PrWriteReply {
  const reply = readExact(value, "pr_write_reply", ["environment_id", "number", "head", "changed"]);

  return {
    environment_id: readUuid(reply, "environment_id"),
    number: reply.uint("number"),
    head: reply.str("head"),
    changed: readParts(reply, "changed"),
  };
}
