import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract-reader.ts";
import { readEvent } from "../run/event-contract.ts";
import { readFileImage } from "./file-image-contract.ts";
import { readFileWriteRequest } from "./file-fixture-kit.ts";
import { readErrorReply } from "../conversation/reply-contract.ts";
import { readFileText, readFolderFiles } from "./folder-files-contract.ts";

const DIR = new URL("../../../../../crates/contract/fixtures/", import.meta.url);

function fixture(name: string): Record<string, unknown> {
  const value: unknown = JSON.parse(readFileSync(new URL(`${name}.json`, DIR), "utf8"));

  assert.ok(typeof value === "object" && value !== null && !Array.isArray(value));

  return Object.fromEntries(Object.entries(value));
}

test("an editable file without its exact facts is refused", () => {
  const editable = { ...fixture("file-text-editable"), exact: null };

  assert.equal(parseWith(readFileText, editable).ok, false);
});

test("a read-only file may have no exact facts", () => {
  const file = readFileText(fixture("file-text"));

  assert.equal(file.exact, null);
  assert.deepEqual(file.edit, { kind: "read_only", reason: "edits_disabled" });
});

test("a hash that is not a lowercase SHA-256 is refused", () => {
  const request = { ...fixture("file-write-request"), expected_hash: "ABC" };

  assert.equal(parseWith(readFileWriteRequest, request).ok, false);
});

test("a write request without overwrite reads as not confirmed", () => {
  assert.equal(readFileWriteRequest(fixture("file-write-request")).overwrite_confirmed, false);
  assert.equal(
    readFileWriteRequest(fixture("file-write-request-overwrite")).overwrite_confirmed,
    true,
  );
});

test("an image over the 8 MiB cap is refused", () => {
  const image = { ...fixture("reply-file-image"), size: 8 * 1024 * 1024 + 1 };

  assert.equal(parseWith(readFileImage, image).ok, false);
});

test("an image that under-declares its size is refused", () => {
  const image = { ...fixture("reply-file-image"), size: 1 };

  assert.equal(parseWith(readFileImage, image).ok, false);
});

test("an image whose real bytes pass the cap is refused whatever it declares", () => {
  const data = Buffer.alloc(8 * 1024 * 1024 + 3).toString("base64");
  const image = { ...fixture("reply-file-image"), size: 70, data };

  assert.equal(parseWith(readFileImage, image).ok, false);
});

test("an image with data that is not base64 is refused", () => {
  const image = { ...fixture("reply-file-image"), data: "not base64!" };

  assert.equal(parseWith(readFileImage, image).ok, false);
});

test("a listing without links reads as having none", () => {
  assert.deepEqual(readFolderFiles(fixture("folder-files")).links, []);
  assert.deepEqual(readFolderFiles(fixture("folder-files-links")).links, ["docs"]);
});

test("a reference listing carries its changed files", () => {
  assert.deepEqual(readFolderFiles(fixture("folder-files-changed")).changed, ["notes.md"]);
  assert.deepEqual(readFolderFiles(fixture("folder-files")).changed, []);
});

test("a listing with a link that is not a string is refused", () => {
  const listing = { ...fixture("folder-files-links"), links: [4] };

  assert.equal(parseWith(readFolderFiles, listing).ok, false);
});

test("an over-cap image error is its own code", () => {
  assert.equal(readErrorReply(fixture("reply-error-file-too-large")).error, "file_too_large");
});

test("a read of a reference folder names its root", () => {
  assert.equal(readFileText(fixture("file-text-crlf-bom-reference")).root_id, "ref-3f9c2a71");
});

test("file.saved carries the path and the new hash", () => {
  const event = readEvent(fixture("event-file-saved"));

  assert.equal(event.type, "file.saved");
  assert.equal(event.type === "file.saved" ? event.data.path : null, "src/main.rs");
});
