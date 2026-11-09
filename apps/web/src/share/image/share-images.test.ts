import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { ShareItem } from "../../contract/transfer/share-contract.ts";
import { imageCount, loadShareImages } from "./share-images.ts";

function user(...attachments: string[]): ShareItem {
  return { kind: "user", time: null, text: "look", starred: false, attachments };
}

const ok = (type: string): ApiResult<Blob> => ({
  kind: "ok",
  status: 200,
  value: new Blob(["abc"], { type }),
});

const refused: ApiResult<Blob> = { kind: "unknown", reason: "over the gate" };

test("images are counted across user turns only", () => {
  const reply: ShareItem = { kind: "reply", text: "ok" };

  assert.equal(imageCount([user("a", "b"), reply, user("c")]), 3);
});

test("each fetched image becomes a data uri and a refused one is skipped", async () => {
  const replies = [ok("image/png"), refused, ok("image/webp")];
  const asked: number[] = [];
  const images = await loadShareImages([user("a", "b"), user("c")], (index) => {
    asked.push(index);

    return Promise.resolve(replies[index] ?? refused);
  });

  assert.deepEqual(asked, [0, 1, 2]);
  assert.equal(images.get(0), "data:image/png;base64,YWJj");
  assert.equal(images.has(1), false);
  assert.equal(images.get(2), "data:image/webp;base64,YWJj");
});

test("a type that is not a shown image is never embedded", async () => {
  const images = await loadShareImages([user("a")], () => Promise.resolve(ok("image/svg+xml")));

  assert.equal(images.size, 0);
});

test("an aborted load stops asking", async () => {
  const controller = new AbortController();
  const asked: number[] = [];

  await loadShareImages(
    [user("a", "b", "c")],
    (index) => {
      asked.push(index);
      controller.abort();

      return Promise.resolve(ok("image/png"));
    },
    controller.signal,
  );

  assert.deepEqual(asked, [0]);
});
