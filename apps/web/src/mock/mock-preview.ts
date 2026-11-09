import { MAX_SLOTS, type PreviewSlot } from "../contract/workspace/preview-contract.ts";
import type { PreviewApi } from "../preview/preview-api.ts";
import type { MockJournal } from "./mock-journal.ts";
import { ok, rejection, type Run } from "./mock-reply.ts";

type MockSlot = { slot: PreviewSlot; openedAt: number };

const SERVERS = [
  { port: 5173, label: "vite" },
  { port: 3000, label: "next" },
];
const SHORT_LIVED = 5174;
const STOPS_AFTER_MS = 8_000;
const GATEWAY_BASE = 41_000;
const TICKET = "0123456789abcdef0123456789abcdef";

const STATES = new WeakMap<MockJournal, Map<number, MockSlot>>();

function slots(journal: MockJournal): Map<number, MockSlot> {
  const found = STATES.get(journal) ?? new Map<number, MockSlot>();

  STATES.set(journal, found);
  return found;
}

function mine(journal: MockJournal, chatId: string): MockSlot[] {
  return [...slots(journal).values()].filter((each) => each.slot.conversation_id === chatId);
}

function viewOf(each: MockSlot, now: number): PreviewSlot {
  const dead = each.slot.upstream_port === SHORT_LIVED && now - each.openedAt > STOPS_AFTER_MS;

  return dead ? { ...each.slot, state: "stopped" } : each.slot;
}

function labelFor(port: number): string | null {
  return SERVERS.find((each) => each.port === port)?.label ?? (port === SHORT_LIVED ? "web" : null);
}

function open(journal: MockJournal, chatId: string, port: number, confirmed: boolean) {
  const known = mine(journal, chatId).find((each) => each.slot.upstream_port === port);

  if (known && viewOf(known, Date.now()).state === "running") {
    return ok(200, { environment_id: journal.environmentId, replayed: true, slot: known.slot });
  }

  if (known) {
    slots(journal).delete(known.slot.slot);
  }

  const label = labelFor(port);
  const free = [...Array(MAX_SLOTS).keys()].find((index) => !slots(journal).has(index));

  if (free === undefined) {
    return rejection(journal, "preview_limit", `${MAX_SLOTS} previews are open; close one first`);
  }

  if (port !== SHORT_LIVED && label === null && !confirmed) {
    return rejection(
      journal,
      "confirm_required",
      "Markhor did not start that server; confirm to open it",
    );
  }

  if (port !== SHORT_LIVED && label === null && port !== 8080) {
    return rejection(journal, "not_found", "nothing answers on that port");
  }

  const slot: PreviewSlot = {
    slot: free,
    conversation_id: chatId,
    upstream_port: port,
    gateway_port: GATEWAY_BASE + free,
    label: label ?? "web",
    state: "running",
  };

  slots(journal).set(free, { slot, openedAt: Date.now() });
  return ok(201, { environment_id: journal.environmentId, replayed: false, slot });
}

export function mockPreviewApi(journal: MockJournal, read: Run, write: Run): PreviewApi {
  const env = journal.environmentId;

  return {
    listPreviewServers: () =>
      read(() => ok(200, { environment_id: env, gateway: "ready" as const, servers: SERVERS })),
    listPreviewSlots: (chatId) =>
      read(() =>
        ok(200, {
          environment_id: env,
          slots: mine(journal, chatId).map((each) => viewOf(each, Date.now())),
        }),
      ),
    openPreview: (chatId, body) => write(() => open(journal, chatId, body.port, body.confirmed)),
    closePreview: (chatId, slot) =>
      write(() => {
        const found = slots(journal).get(slot);

        if (found?.slot.conversation_id !== chatId) {
          return rejection(journal, "not_found", "no such preview in this chat");
        }

        slots(journal).delete(slot);
        return ok(200, { environment_id: env });
      }),
    previewTicket: (chatId, slot) =>
      write(() => {
        const found = slots(journal).get(slot);

        if (found?.slot.conversation_id !== chatId) {
          return rejection(journal, "not_found", "no such preview in this chat");
        }

        return ok(200, {
          environment_id: env,
          gateway_port: found.slot.gateway_port,
          enter_path: `/__markhor/enter?ticket=${TICKET}`,
          expires_in_secs: 60,
        });
      }),
    previewLocation: (chatId, slot) =>
      write(() => {
        const found = slots(journal).get(slot);

        if (found?.slot.conversation_id !== chatId) {
          return rejection(journal, "not_found", "no such preview in this chat");
        }

        return ok(200, { environment_id: env, slot, path: null });
      }),
  };
}
