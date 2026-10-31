import { watchedPort } from "../../workers/watched-worker-port.ts";
import {
  createMathClient,
  type MathClient,
  type MathHandlers,
  type MathLink,
} from "./rich-math-client.ts";
import type { MathRequest, MathResponse } from "./rich-math-protocol.ts";

const MATH_TIMEOUT_MS = 3_000;

function spawnMathWorker(handlers: MathHandlers): MathLink {
  const worker = new Worker(new URL("./rich-math.worker.ts", import.meta.url), {
    type: "module",
  });

  return watchedPort<MathRequest, MathResponse>(worker, handlers, "math worker");
}

let shared: MathClient | null = null;

/* the worker starts with the first formula */
export function mathClient(): MathClient {
  shared ??= createMathClient({ spawn: spawnMathWorker, timeoutMs: MATH_TIMEOUT_MS });

  return shared;
}
