import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../../api/api-result.ts";
import type { Decode, HttpCall } from "../../api/http-call.ts";
import { createHttpPagesApi } from "./page-api.ts";

const LINK_ID = "0123456789abcdef0123456789abcdef";
const BODY = JSON.stringify({
  link_id: LINK_ID,
  url: `/page/${LINK_ID}`,
  title: "Orbit toy",
  size: 2048,
  expires_in_secs: 600,
});

function recorder(reply: string): { call: HttpCall; seen: [string, string, unknown][] } {
  const seen: [string, string, unknown][] = [];
  const call: HttpCall = async <T>(
    method: string,
    path: string,
    decode: Decode<T>,
    body?: unknown,
  ): Promise<ApiResult<T>> => {
    seen.push([method, path, body]);

    const parsed = decode(reply);

    return parsed.ok
      ? { kind: "ok", status: 200, value: parsed.value }
      : { kind: "unknown", reason: parsed.error };
  };

  return { call, seen };
}

test("opening a page posts the path to the chat and builds absolute urls", async () => {
  const { call, seen } = recorder(BODY);
  const result = await createHttpPagesApi(call, "https://box.example").openPage("c1", "out/a.html");

  assert.deepEqual(seen, [["POST", "/v1/conversations/c1/pages", { path: "out/a.html" }]]);
  assert.equal(result.kind === "ok" && result.value.playUrl, `https://box.example/page/${LINK_ID}`);
  assert.equal(
    result.kind === "ok" && result.value.stillUrl,
    `https://box.example/page/${LINK_ID}?still=1`,
  );
});

test("a hub peer base url cannot mint page links", async () => {
  const api = createHttpPagesApi(recorder(BODY).call, "markhor-hub:peer");

  assert.equal((await api.openPage("c", "a.html")).kind, "unknown");
});

test("renewing posts to the link and returns the seconds left", async () => {
  const { call, seen } = recorder('{"expires_in_secs":600}');
  const result = await createHttpPagesApi(call, "").renewPage(LINK_ID);

  assert.deepEqual(seen, [["POST", `/v1/pages/${LINK_ID}/renew`, {}]]);
  assert.equal(result.kind === "ok" && result.value, 600);
});
