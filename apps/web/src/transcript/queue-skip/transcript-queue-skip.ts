import type { MarkhorEvent } from "../../contract/run/event-contract.ts";

const ADMISSION_EVENTS: ReadonlySet<MarkhorEvent["type"]> = new Set([
  "command.accepted",
  "command.resolved",
  "command.promoted",
  "command.requeued",
  "queue.paused",
  "queue.resumed",
  "queue.reordered",
  "run.started",
  "run.ended",
]);

/* events that can change a queued wait */
export function changesQueueSkip(event: MarkhorEvent): boolean {
  return ADMISSION_EVENTS.has(event.type);
}
