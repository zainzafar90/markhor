import type { TestContext } from "node:test";

import { createFrameClient } from "./rich-diagram-frame-client.ts";
import type { FrameEvents, FramePort } from "./rich-diagram-frame-types.ts";
import type { DiagramTheme, FrameRequest } from "./rich-diagram-protocol.ts";

export const THEME: DiagramTheme = { signature: "t", dark: false, vars: {} };

export const SVG = '<svg viewBox="0 0 200 100"></svg>';

export function harness(
  context: TestContext,
  options = { timeoutMs: 3_000, readyTimeoutMs: 10_000, idleMs: 60_000 },
) {
  context.mock.timers.enable({ apis: ["setTimeout"] });

  const posted: FrameRequest[] = [];
  const ports: Array<{ events: FrameEvents; destroyed: boolean }> = [];
  const client = createFrameClient({
    ...options,
    open(events): FramePort {
      const record = { events, destroyed: false };

      ports.push(record);

      return {
        post: (request) => posted.push(request),
        destroy: () => {
          record.destroyed = true;
        },
      };
    },
  });

  return {
    client,
    posted,
    ports,
    ready: () => ports.at(-1)?.events.onReply({ type: "ready" }),
    done: (id: number, svg = SVG) => ports.at(-1)?.events.onReply({ type: "done", id, svg }),
    tick: (ms: number) => context.mock.timers.tick(ms),
  };
}
