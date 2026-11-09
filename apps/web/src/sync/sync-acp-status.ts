import type { MarkhorEvent } from "../contract/run/event-contract.ts";

/* acp reach status may have moved */
export function acpStatusMoved(event: MarkhorEvent, acpChats: Set<string>): boolean {
  const chat = event.conversation_id;

  if (chat === null) {
    return false;
  }

  if (event.type === "run.started") {
    if (event.data.harness !== "acp") {
      return false;
    }

    acpChats.add(chat);
    return true;
  }

  return event.type === "run.ended" && (acpChats.has(chat) || event.data.status === "failed");
}
