import type { HandoffApi } from "../handoff/handoff-api.ts";
import { previewMockHandoff } from "./mock-handoff-preview.ts";
import { switchMockAgent } from "./mock-handoff-switch.ts";
import type { MockJournal } from "./mock-journal.ts";
import type { Run } from "./mock-reply.ts";

export function mockHandoffApi(journal: MockJournal, read: Run, write: Run): HandoffApi {
  return {
    switchAgent: (chatId, body) => write(() => switchMockAgent(journal, chatId, body)),
    getHandoff: (chatId) => read(() => previewMockHandoff(journal, chatId)),
  };
}
