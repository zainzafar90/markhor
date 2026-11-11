import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { parseWith } from "../contract/contract-reader.ts";
import { readMediaLink } from "./media-link-contract.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const LINK: Record<string, unknown> = JSON.parse(
  readFileSync(new URL("reply-media-link.json", FIXTURES), "utf8"),
);

test("a media link reply reads its path and size", () => {
  const link = readMediaLink(LINK);

  assert.equal(link.path, "/v1/media-links/0123456789abcdef0123456789abcdef");
  assert.equal(link.size, 26);
});

test("a link that is not a media-links path is refused", () => {
  for (const path of [
    "https://evil.example/v1/media-links/0123456789abcdef0123456789abcdef",
    "/v1/media-links/../conversations",
    "/v1/media-links/0123456789ABCDEF0123456789ABCDEF",
    "/v1/media-links/0123456789abcdef0123456789abcdef?token=x",
  ]) {
    assert.equal(parseWith(readMediaLink, { ...LINK, path }).ok, false, path);
  }
});
