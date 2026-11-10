import assert from "node:assert/strict";
import { test } from "node:test";

import { strToU8, zipSync } from "fflate";

import { unzipJsonFiles } from "./openvsx-unzip.ts";

const json = (text: string) => strToU8(text);

test("only JSON under extension/ is returned", async () => {
  const zip = zipSync({
    "extension/package.json": json("{}"),
    "extension/themes/a.json": json('{"colors":{}}'),
    "extension/readme.md": json("hi"),
    "extension.vsixmanifest": json("<x/>"),
  });
  const files = await unzipJsonFiles(zip);

  assert.deepEqual([...files.keys()].toSorted(), [
    "extension/package.json",
    "extension/themes/a.json",
  ]);
});

test("any entry with a path trick rejects the whole package", async () => {
  for (const name of ["extension/../evil.json", "../evil.json", "/abs.json"]) {
    const zip = zipSync({ "extension/package.json": json("{}"), [name]: json("{}") });

    await assert.rejects(unzipJsonFiles(zip), /unsafe file path/, name);
  }
});

test("a JSON entry over the size cap is refused", async () => {
  const zip = zipSync({ "extension/big.json": new Uint8Array(600 * 1024).fill(32) });

  await assert.rejects(unzipJsonFiles(zip), /too large/);
});

test("a package that unpacks past the cap is refused", async () => {
  const entries: Record<string, Uint8Array> = {};

  for (let each = 0; each < 140; each += 1) {
    entries[`extension/blob${each}.bin`] = new Uint8Array(500 * 1024);
  }

  await assert.rejects(unzipJsonFiles(zipSync(entries)), /more than is safe/);
});

test("too many entries are refused", async () => {
  const entries: Record<string, Uint8Array> = {};

  for (let each = 0; each < 2001; each += 1) {
    entries[`extension/f${each}.txt`] = new Uint8Array(0);
  }

  await assert.rejects(unzipJsonFiles(zipSync(entries)), /more than is safe/);
});

test("a download over the size cap is refused before unzipping", async () => {
  await assert.rejects(unzipJsonFiles(new Uint8Array(16 * 1024 * 1024)), /too large/);
});

test("bytes that are not a zip give a clear error", async () => {
  await assert.rejects(unzipJsonFiles(new Uint8Array([1, 2, 3, 4])), /could not be opened/);
});
