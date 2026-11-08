import { describeFailure } from "../../api/markhor-api.ts";
import type { ApiResult } from "../../api/api-result.ts";

type RecoveryOutcome = { kind: "done" } | { kind: "failed"; message: string };

/* the server owns every step */
export async function runRecoveryAction(
  call: () => Promise<ApiResult<unknown>>,
): Promise<RecoveryOutcome> {
  const result = await call();

  if (result.kind !== "ok") {
    return { kind: "failed", message: describeFailure(result) };
  }

  return { kind: "done" };
}
