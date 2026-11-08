import type { EventBody, MarkhorEvent } from "../../contract/run/event-contract.ts";
import type { MockJournal } from "../mock-journal.ts";

/* journals events outside any chat's transcript */
export function emitWorkspace(
  journal: MockJournal,
  conversationId: string | null,
  body: EventBody,
): void {
  journal.seq += 1;

  const event: MarkhorEvent = {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    conversation_id: conversationId,
    run_id: null,
    command_id: null,
    at: new Date().toISOString().replace(/\.\d{3}Z$/, "Z"),
    ...body,
  };

  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));
}
