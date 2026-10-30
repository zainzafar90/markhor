import { describeFailure, type ApiResult } from "../api/markhor-api.ts";

/* a refusal already reads as a sentence */
export function accountFailure(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): string {
  return result.kind === "rejected" ? result.error.message : describeFailure(result);
}
