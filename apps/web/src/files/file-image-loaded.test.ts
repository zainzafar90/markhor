import assert from "node:assert/strict";
import { test } from "node:test";

import type { FileImage } from "../contract/workspace/file-image-contract.ts";
import { loadedImage } from "./file-image-loaded.ts";

const SVG_BASE64 = Buffer.from("<svg/>").toString("base64");

function reply(media_type: FileImage["media_type"], data: string, size: number): FileImage {
  return { environment_id: "e", root_id: null, path: "a", size, media_type, data };
}

test("an svg keeps its base64 as a data url without decoding", () => {
  const image = loadedImage(reply("svg", SVG_BASE64, 6));

  assert.deepEqual(image, {
    kind: "svg",
    type: "image/svg+xml",
    size: 6,
    url: `data:image/svg+xml;base64,${SVG_BASE64}`,
  });
});

test("a raster decodes to a typed blob", async () => {
  const image = loadedImage(reply("png", Buffer.from([1, 2, 3]).toString("base64"), 3));

  assert.equal(image.kind, "raster");
  assert.equal(image.type, "image/png");
  assert.equal(image.size, 3);

  if (image.kind === "raster") {
    assert.deepEqual([...new Uint8Array(await image.blob.arrayBuffer())], [1, 2, 3]);
    assert.equal(image.blob.type, "image/png");
  }
});
