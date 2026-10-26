import { backoffDelayMs } from "../api/retry-backoff.ts";
import type { ApiResult } from "../api/zenro-api.ts";
import type { TerminalInput, TerminalInputReply } from "../contract/terminal-contract.ts";
import { encodeBytes } from "./terminal-base64.ts";
import {
  createInputQueue,
  enqueueInput,
  nextWrite,
  settleReply,
  type InputQueue,
} from "./terminal-input-queue.ts";

export type InputPumpOptions = {
  clientId?: string;
  send(body: TerminalInput): Promise<ApiResult<TerminalInputReply>>;
  sleep?(ms: number): Promise<void>;
  /* the pump has stopped; the message says why */
  onRefused(message: string): void;
};

export type InputPump = {
  write(bytes: Uint8Array): void;
  /* resolves when everything queued was acknowledged or the pump stopped */
  idle(): Promise<void>;
  dispose(): void;
};

const RETRYABLE = new Set(["rate_limited", "persistence_failed"]);

function retryable(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): boolean {
  return result.kind === "unknown" || RETRYABLE.has(result.error.error);
}

function refusal(result: Exclude<ApiResult<unknown>, { kind: "ok" }>): string {
  return result.kind === "rejected" ? result.error.message : result.reason;
}

export function createInputPump(options: InputPumpOptions): InputPump {
  const sleep = options.sleep ?? ((ms) => new Promise<void>((resolve) => setTimeout(resolve, ms)));
  let queue: InputQueue = createInputQueue(options.clientId);
  let running: Promise<void> | null = null;
  let stopped = false;

  async function drain(): Promise<void> {
    let attempt = 0;

    for (let write = nextWrite(queue); write !== null && !stopped; write = nextWrite(queue)) {
      const result = await options.send({
        client_id: queue.clientId,
        seq: write.seq,
        data: encodeBytes(write.data),
      });

      if (result.kind === "ok") {
        attempt = 0;
        queue = settleReply(queue, result.value).queue;
      } else if (retryable(result)) {
        await sleep(backoffDelayMs(attempt));
        attempt += 1;
      } else {
        stopped = true;
        options.onRefused(refusal(result));
      }
    }

    running = null;
  }

  return {
    write(bytes) {
      if (stopped) {
        return;
      }

      const added = enqueueInput(queue, bytes);

      if (added.kind === "full") {
        options.onRefused("Too much input is waiting to send; wait for the connection to return.");
        return;
      }

      queue = added.queue;
      running ??= drain();
    },
    idle: () => running ?? Promise.resolve(),
    dispose() {
      stopped = true;
    },
  };
}
