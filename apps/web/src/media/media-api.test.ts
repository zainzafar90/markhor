import assert from "node:assert/strict";
import { test } from "node:test";

import type { ApiResult } from "../api/api-result.ts";
import { createHttpMediaApi } from "./media-api.ts";

test("a media read asks the chat's media route for the path and root", async () => {
  const paths: string[] = [];
  const blob = async (path: string): Promise<ApiResult<Blob>> => {
    paths.push(path);

    return { kind: "ok", status: 200, value: new Blob(["x"]) };
  };
  const api = createHttpMediaApi(blob);

  await api.readMedia("c1", "out/talk.mp3");
  await api.readMedia("c1", "a.mp4", "/refs/docs");

  assert.deepEqual(paths, [
    "/v1/conversations/c1/media?path=out%2Ftalk.mp3",
    "/v1/conversations/c1/media?path=a.mp4&root_id=%2Frefs%2Fdocs",
  ]);
});
