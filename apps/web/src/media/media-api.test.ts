import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import type { Decode, HttpCall } from "../api/http-call.ts";
import { createHttpMediaApi, linkBase } from "./media-api.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const LINK = readFileSync(new URL("reply-media-link.json", FIXTURES), "utf8");
const LINK_PATH = "/v1/media-links/0123456789abcdef0123456789abcdef";

const noBlob = async (): Promise<ApiResult<Blob>> => ({ kind: "unknown", reason: "unused" });

function recorder(): { call: HttpCall; paths: string[] } {
  const paths: string[] = [];
  const call: HttpCall = async <T>(
    _method: string,
    path: string,
    decode: Decode<T>,
  ): Promise<ApiResult<T>> => {
    paths.push(path);

    const parsed = decode(LINK);

    return parsed.ok
      ? { kind: "ok", status: 200, value: parsed.value }
      : { kind: "unknown", reason: parsed.error };
  };

  return { call, paths };
}

test("a media read asks the chat's media route for the path and root", async () => {
  const paths: string[] = [];
  const blob = async (path: string): Promise<ApiResult<Blob>> => {
    paths.push(path);

    return { kind: "ok", status: 200, value: new Blob(["x"]) };
  };
  const api = createHttpMediaApi(blob, recorder().call, "");

  await api.readMedia("c1", "out/talk.mp3");
  await api.readMedia("c1", "a.mp4", "/refs/docs");

  assert.deepEqual(paths, [
    "/v1/conversations/c1/media?path=out%2Ftalk.mp3",
    "/v1/conversations/c1/media?path=a.mp4&root_id=%2Frefs%2Fdocs",
  ]);
});

test("a media link becomes a src on the same server, never carrying the token", async () => {
  const { call, paths } = recorder();
  const here = await createHttpMediaApi(noBlob, call, "").linkMedia("c1", "a.mp4", "/r");
  const paired = await createHttpMediaApi(noBlob, call, "https://mac.example:7420").linkMedia(
    "c1",
    "a.mp4",
  );

  assert.deepEqual(paths, [
    "/v1/conversations/c1/media/link?path=a.mp4&root_id=%2Fr",
    "/v1/conversations/c1/media/link?path=a.mp4",
  ]);
  assert.deepEqual(here, { kind: "ok", status: 200, value: { url: LINK_PATH, size: 26 } });
  assert.equal(paired.kind === "ok" && paired.value.url, `https://mac.example:7420${LINK_PATH}`);
});

test("hub peers never mint, so their media keeps the whole download", async () => {
  const { call, paths } = recorder();
  const api = createHttpMediaApi(noBlob, call, "/v1/peers/mac");

  assert.equal((await api.linkMedia("c1", "a.mp4")).kind, "unknown");
  assert.deepEqual(paths, []);
  assert.equal(linkBase("/v1/peers/mac"), null);
  assert.equal(linkBase("javascript:alert(1)"), null);
  assert.equal(linkBase("http://100.64.0.9:7420"), "http://100.64.0.9:7420");
});
