import {
  createMathClient,
  type MathClient,
  type MathHandlers,
  type MathLink,
} from "./rich-math-client.ts";
import type { MathResponse } from "./rich-math-protocol.ts";

const MATH_TIMEOUT_MS = 3_000;

function spawnMathWorker(handlers: MathHandlers): MathLink {
  const worker = new Worker(new URL("./rich-math.worker.ts", import.meta.url), {
    type: "module",
  });

  worker.addEventListener("message", (event: MessageEvent<MathResponse>) => {
    handlers.onResponse(event.data);
  });
  worker.addEventListener("error", (event) => {
    event.preventDefault();
    console.warn("zenro: math worker crashed", event.message);
    handlers.onCrash(event.message || "math worker error");
  });
  worker.addEventListener("messageerror", () => {
    handlers.onCrash("unreadable math worker message");
  });

  return {
    send: (request) => worker.postMessage(request, { transfer: [] }),
    terminate: () => worker.terminate(),
  };
}

let shared: MathClient | null = null;

/* the worker starts with the first formula */
export function mathClient(): MathClient {
  shared ??= createMathClient({ spawn: spawnMathWorker, timeoutMs: MATH_TIMEOUT_MS });

  return shared;
}
