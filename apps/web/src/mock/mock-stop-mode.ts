import type { ApiResult } from "../api/api-result.ts";
import type { MockJournal } from "./mock-journal.ts";
import { rejection } from "./mock-reply.ts";

/* ?stop=slow answers after the client gives up; ?stop=refuse says no */
type MockStopMode = "slow" | "refuse" | null;

const SLOW_MS = 15_000;
const REFUSE_MS = 2_500;

export function mockStopMode(): MockStopMode {
  const value = new URLSearchParams(globalThis.location?.search ?? "").get("stop");

  return value === "slow" || value === "refuse" ? value : null;
}

export async function stalledInterrupt<T>(
  mode: Exclude<MockStopMode, null>,
  journal: MockJournal,
  run: () => Promise<ApiResult<T>>,
): Promise<ApiResult<T>> {
  await new Promise((resolve) => setTimeout(resolve, mode === "slow" ? SLOW_MS : REFUSE_MS));

  return mode === "slow" ? run() : rejection(journal, "unsupported", "Stop is not available here");
}
