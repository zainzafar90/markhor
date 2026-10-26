import engineAsset from "mermaid/dist/mermaid.min.js?url";

import { createFrameClient } from "./rich-diagram-frame-client.ts";
import { openDiagramFrame } from "./rich-diagram-iframe.ts";
import {
  createDiagramService,
  DIAGRAM_CACHE_BYTES,
  type DiagramService,
} from "./rich-diagram-service.ts";

/* the spec's per-diagram cap */
const DRAW_TIMEOUT_MS = 3_000;

/* the engine is a few MiB of script; a slow link needs time */
const START_TIMEOUT_MS = 20_000;

const IDLE_MS = 60_000;

let shared: DiagramService | null = null;

/* the frame, and the engine inside it, load on the first diagram */
export function diagramService(): DiagramService {
  shared ??= createDiagramService({
    budgetBytes: DIAGRAM_CACHE_BYTES,
    client: createFrameClient({
      open: (events) =>
        openDiagramFrame(document, new URL(engineAsset, location.href).href, events),
      timeoutMs: DRAW_TIMEOUT_MS,
      readyTimeoutMs: START_TIMEOUT_MS,
      idleMs: IDLE_MS,
    }),
  });

  return shared;
}
