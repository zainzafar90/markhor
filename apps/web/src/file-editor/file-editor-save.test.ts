import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/markhor-api.ts";
import type {
  FileWriteReply,
  FileWriteRequest,
} from "../contract/workspace/file-write-contract.ts";
import type { FileText } from "../contract/workspace/folder-files-contract.ts";
import type { ErrorCode } from "../contract/conversation/reply-contract.ts";
import { performSave, type SaveDeps } from "./file-editor-save.ts";

const BASE = "a".repeat(64);
const SAVED = "b".repeat(64);
const ENV = "01920000-0000-7000-8000-00000000e001";

function reply(hash: string): ApiResult<FileWriteReply> {
  return { kind: "ok", status: 200, value: { environment_id: ENV, path: "a.ts", hash, size: 3 } };
}

function rejected(error: ErrorCode, message: string): ApiResult<FileWriteReply> {
  return {
    kind: "rejected",
    status: 409,
    error: { environment_id: ENV, error, message },
    retryAfterMs: null,
  };
}

function disk(text: string, hash: string): ApiResult<FileText> {
  return {
    kind: "ok",
    status: 200,
    value: {
      environment_id: ENV,
      root_id: null,
      path: "a.ts",
      size: text.length,
      text,
      truncated: false,
      exact: { hash, line_ending: "lf", bom: false },
      edit: { kind: "editable" },
    },
  };
}

function deps(
  write: ApiResult<FileWriteReply>,
  read: ApiResult<FileText>,
): SaveDeps & {
  sent: FileWriteRequest[];
} {
  const sent: FileWriteRequest[] = [];

  return {
    sent,
    write: async (request) => {
      sent.push(request);

      return write;
    },
    read: async () => read,
    reportUnauthorized: () => {},
  };
}

const ARGS = { path: "a.ts", draft: "mine\n", baseHash: BASE, overwrite: false };

test("a saved reply carries the new hash and sends the base hash it was opened at", async () => {
  const fake = deps(reply(SAVED), disk("x", "c".repeat(64)));

  assert.deepEqual(await performSave(fake, ARGS), { kind: "saved", hash: SAVED });
  assert.deepEqual(fake.sent, [
    { path: "a.ts", text: "mine\n", expected_hash: BASE, overwrite_confirmed: false },
  ]);
});

test("an overwrite is sent as confirmed", async () => {
  const fake = deps(reply(SAVED), disk("x", "c".repeat(64)));

  await performSave(fake, { ...ARGS, overwrite: true });

  assert.equal(fake.sent[0]?.overwrite_confirmed, true);
});

test("file_conflict is a conflict and never re-reads as success", async () => {
  const fake = deps(rejected("file_conflict", "changed"), disk("mine\n", SAVED));

  assert.deepEqual(await performSave(fake, ARGS), { kind: "conflict" });
});

test("any other rejection fails with the server's message", async () => {
  const fake = deps(rejected("unsupported", "file edits are off"), disk("x", BASE));

  const outcome = await performSave(fake, ARGS);

  assert.equal(outcome.kind, "failed");
  assert.match(
    outcome.kind === "failed" ? outcome.message : "",
    /can't do that: file edits are off/,
  );
});

test("a timed-out save whose text landed reads as saved", async () => {
  const fake = deps({ kind: "unknown", reason: "request timed out" }, disk("mine\n", SAVED));

  assert.deepEqual(await performSave(fake, ARGS), { kind: "saved", hash: SAVED });
});

test("a timed-out save that never landed fails and can be retried", async () => {
  const fake = deps({ kind: "unknown", reason: "request timed out" }, disk("old\n", BASE));
  const outcome = await performSave(fake, ARGS);

  assert.equal(outcome.kind, "failed");
});

test("a timed-out save with someone else's version on disk is a conflict", async () => {
  const fake = deps(
    { kind: "unknown", reason: "request timed out" },
    disk("agent\n", "d".repeat(64)),
  );

  assert.deepEqual(await performSave(fake, ARGS), { kind: "conflict" });
});

test("a timed-out save that cannot be re-read fails and says it is unconfirmed", async () => {
  const fake = deps(
    { kind: "unknown", reason: "request timed out" },
    { kind: "unknown", reason: "network error" },
  );
  const outcome = await performSave(fake, ARGS);

  assert.equal(outcome.kind, "failed");
  assert.match(outcome.kind === "failed" ? outcome.message : "", /could not confirm/i);
});
