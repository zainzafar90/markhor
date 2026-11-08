import type { PrPart } from "../contract/git/pull-request-facts-contract.ts";
import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { nowIso, type MockJournal } from "./mock-journal.ts";
import { REPO } from "./mock-pr-scenes.ts";

/* project level: no conversation, like the server */
export function announcePr(
  journal: MockJournal,
  number: number,
  head: string | null,
  parts: readonly PrPart[],
): void {
  journal.seq += 1;

  const event: MarkhorEvent = {
    environment_id: journal.environmentId,
    journal_generation: journal.generation,
    seq: journal.seq,
    conversation_id: null,
    run_id: null,
    command_id: null,
    at: nowIso(),
    type: "pr.updated",
    data: { repo: REPO, number, head, parts: [...parts] },
  };

  journal.events.push(event);
  journal.listeners.forEach((listener) => listener(event));
}
