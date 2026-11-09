import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { Decode, HttpCall } from "../api/http-call.ts";
import type { ApiResult } from "../api/api-result.ts";
import { createHttpFilesApi } from "./files-api.ts";

const FIXTURES = new URL("../../../../crates/contract/fixtures/", import.meta.url);
const IMAGE = readFileSync(new URL("reply-file-image.json", FIXTURES), "utf8");
const LIST = readFileSync(new URL("folder-files.json", FIXTURES), "utf8");

function recorder(body: string): { call: HttpCall; paths: string[] } {
  const paths: string[] = [];
  const call: HttpCall = async <T>(
    _method: string,
    path: string,
    decode: Decode<T>,
  ): Promise<ApiResult<T>> => {
    paths.push(path);

    const parsed = decode(body);

    return parsed.ok
      ? { kind: "ok", status: 200, value: parsed.value }
      : { kind: "unknown", reason: parsed.error };
  };

  return { call, paths };
}

test("an image comes back as a blob typed from the sniffed type", async () => {
  const { call, paths } = recorder(IMAGE);
  const result = await createHttpFilesApi(call).readImage("c1", "docs/pixel.png");

  assert.equal(result.kind, "ok");
  assert.equal(paths[0], "/v1/conversations/c1/image?path=docs%2Fpixel.png");

  if (result.kind === "ok") {
    assert.equal(result.value.type, "image/png");
    assert.equal(result.value.size, 70);
  }
});

test("an svg blob is typed as an image so it can never run as a page", async () => {
  const svg = JSON.stringify({ ...JSON.parse(IMAGE), media_type: "svg", size: 70 });
  const result = await createHttpFilesApi(recorder(svg).call).readImage("c1", "a.svg");

  assert.equal(result.kind === "ok" ? result.value.type : null, "image/svg+xml");
});

test("a reply that under-declares its size is not turned into a blob", async () => {
  const lying = JSON.stringify({ ...JSON.parse(IMAGE), size: 1 });
  const result = await createHttpFilesApi(recorder(lying).call).readImage("c1", "a.png");

  assert.equal(result.kind, "unknown");
});

test("a reference folder read names its root in the query", async () => {
  const { call, paths } = recorder(IMAGE);

  await createHttpFilesApi(call).readImage("c1", "a.png", "/refs/docs");

  assert.equal(paths[0], "/v1/conversations/c1/image?path=a.png&root_id=%2Frefs%2Fdocs");
});

test("a fresh listing asks the server to skip its cache", async () => {
  const { call, paths } = recorder(LIST);
  const api = createHttpFilesApi(call);

  await api.listFiles("c1");
  await api.listFiles("c1", { fresh: true });
  await api.listFiles("c1", { rootId: "/refs/a", fresh: true });

  assert.deepEqual(paths, [
    "/v1/conversations/c1/files",
    "/v1/conversations/c1/files?fresh=true",
    "/v1/conversations/c1/files?root_id=%2Frefs%2Fa&fresh=true",
  ]);
});

test("a project icon is read from the project's icon route as an image", async () => {
  const { call, paths } = recorder(IMAGE);
  const result = await createHttpFilesApi(call).readProjectIcon("p 1");

  assert.equal(paths[0], "/v1/projects/p%201/icon");
  assert.equal(result.kind === "ok" ? result.value.type : null, "image/png");
});
