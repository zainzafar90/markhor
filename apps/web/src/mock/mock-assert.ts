import assert from "node:assert/strict";

import type { ApiResult } from "../api/markhor-api.ts";

export function okValue<T>(result: ApiResult<T>): T {
  assert.ok(result.kind === "ok", JSON.stringify(result));

  return result.value;
}

export function rejectionOf(result: ApiResult<unknown>): string {
  assert.ok(result.kind === "rejected", JSON.stringify(result));

  return result.error.error;
}
