// Server queue rows in server order. Local text is attached only where a
// verified receipt (same environment, conversation, command ID and queue
// position) proves the row is that intent; local data never decides order.

import type { QueueView } from "./intake-types";
import type { PendingRecord } from "./pending-store";

export type QueueRow = {
  position: number;
  commandId: string;
  model: string;
  /** Text is known only for verified commands sent from this browser. */
  text: string | null;
};

export function queueRows(view: QueueView, records: readonly PendingRecord[]): QueueRow[] {
  const verified = new Map<string, PendingRecord>();
  for (const r of records) {
    if (
      r.state === "accepted" &&
      r.receipt &&
      r.environmentId === view.environment_id &&
      r.conversationId === view.conversation_id &&
      r.receipt.command_id === r.commandId
    ) {
      verified.set(r.commandId, r);
    }
  }
  return view.entries
    .toSorted((a, b) => a.position - b.position)
    .map((entry) => {
      const mine = verified.get(entry.command_id);
      const proven = mine?.receipt?.queue_position === entry.position;
      return {
        position: entry.position,
        commandId: entry.command_id,
        model: entry.model,
        text: proven && mine ? mine.text : null,
      };
    });
}
