import type { DiffFile } from "../contract/git/git-contract.ts";
import type { MockApi } from "./mock-api.ts";
import {
  ask,
  ended,
  lines,
  plan,
  runForever,
  seedLive,
  stamp,
  steps,
  MINUTE_MS,
} from "./mock-demo-deck-live.ts";
import type { VpsProjects } from "./mock-demo-workspace.ts";
import { markMockConversation, mockMarks } from "./mock-marks.ts";
import { gitExtra } from "./workspace/mock-git-status.ts";
import {
  seedDiff,
  seedProject,
  seedTurnDiffs,
  textFile,
  worktreeOf,
} from "./workspace/mock-workspace-seed.ts";

const CONNECTION_STEPS = [
  "Group servers by machine",
  "Rows at 44 px, device under the name",
  "Check it in the running app",
  "Row test",
  "Empty state copy",
  "Remove the old list",
  "Push",
];

const QUIET_MS = 3 * 60 * MINUTE_MS;

function seedConnections(api: MockApi, markhor: string): void {
  const chat = seedLive(api, {
    title: "Connections, part 2",
    harness: "claude",
    place: { projectId: markhor, mode: "worktree" },
    reply: "Wiring the relay handshake next.",
  });
  const worktree = worktreeOf(api, chat.id);
  const files = ["relay.ts", "handshake.ts", "peers.ts", "pairing.ts"].map((name) =>
    textFile(`src/connections/${name}`, { add: lines(3, "add"), remove: lines(1, "drop") }),
  );

  plan(api, chat, CONNECTION_STEPS, 3);
  runForever(chat, 12.07);
  [1, 2].forEach((index) => {
    const child = seedLive(api, {
      title: index === 1 ? "Audit reconnect timers" : "Map the relay events",
      harness: "claude",
      place: { projectId: markhor, mode: "in_folder" },
      reply: "Reading the sources.",
    });

    child.startedBy = chat.id;
    runForever(child);
    stamp(child, 1);
  });
  Object.assign(worktree, { branch: "connections-2", uncommitted: 4, unpushed: 2 });
  gitExtra(api.server.journal, chat.id).pushed = true;
  seedDiff(api, chat.id, files);
  stamp(chat, 1);
}

function seedUsage(api: MockApi, markhor: string): void {
  const chat = seedLive(api, {
    title: "Usage limits view",
    harness: "opencode",
    place: { projectId: markhor, mode: "in_folder" },
    reply: "Drafting the limits card.",
  });

  plan(api, chat, steps(5, "Usage step"), 2);
  runForever(chat, 31.17);
  stamp(chat, 31);
}

function seedPicker(api: MockApi): void {
  const meelio = seedProject(api, {
    folder: "projects/meelio",
    isGitRepo: true,
    remote: true,
    daysAgo: 0,
  });
  const chat = seedLive(api, {
    title: "Model picker polish",
    harness: "claude",
    place: { projectId: meelio, mode: "in_folder" },
    reply: "The picker spacing and the empty state are done.",
  });
  const picker: DiffFile = textFile("src/models/model-picker.tsx", {
    add: lines(60, "add"),
    remove: lines(15, "drop"),
  });
  const empty: DiffFile = textFile("src/models/model-empty.tsx", {
    add: lines(24, "add"),
    remove: lines(6, "drop"),
  });

  seedDiff(api, chat.id, [picker, empty]);
  ended(api, chat, "completed");
  seedTurnDiffs(api, chat.id, [{ files: [] }, { files: [picker, empty] }]);
  stamp(chat, 44);
}

/* the current environment's live chats, newest first on the Deck */
export function seedDeckDemoVps(api: MockApi, projects: VpsProjects): void {
  seedConnections(api, projects.markhor);
  seedUsage(api, projects.markhor);
  seedPicker(api);
}

/* the work you would pin */
export function pinConnections(api: MockApi): void {
  const { journal } = api.server;
  const chat = [...journal.conversations.values()].find(
    (each) => each.title === "Connections, part 2",
  );

  if (chat) {
    markMockConversation(journal, chat.id, { mark: "pin", pinned: true });
  }
}

/* the second environment's live chats */
export function seedDeckDemoMac(api: MockApi): void {
  const ops = seedProject(api, {
    folder: "code/markhor-ops",
    isGitRepo: true,
    remote: true,
    daysAgo: 0,
  });
  const adapter = seedProject(api, {
    folder: "code/pi-adapter",
    isGitRepo: true,
    remote: true,
    daysAgo: 0,
  });
  const health = seedLive(api, {
    title: "VPS deploy health check",
    harness: "codex",
    place: { projectId: ops, mode: "in_folder" },
    reply: "Caddy needs a restart.",
  });
  const retry = seedLive(api, {
    title: "Retry and backoff",
    harness: "pi",
    place: { projectId: adapter, mode: "in_folder" },
    reply: "Two tests still fail.",
  });

  ask(api, health, "Restart caddy? Connections drop about 2 s.");
  stamp(health, 6);
  ended(api, retry, "failed");
  /* a failed run pauses the queue, shown as Stopped */
  retry.pausedReason = "run failed";
  stamp(retry, 18);
}

const DEMO_TITLES: ReadonlySet<string> = new Set([
  "Connections, part 2",
  "Audit reconnect timers",
  "Map the relay events",
  "Usage limits view",
  "Model picker polish",
  "VPS deploy health check",
  "Retry and backoff",
]);

/* chats outside the demo leave the Deck: idle ones sink, the rest are shelved */
export function quietBackground(api: MockApi): void {
  const { journal } = api.server;
  const sunk = Date.now() - QUIET_MS;
  let sunkCount = 0;

  for (const chat of journal.conversations.values()) {
    if (DEMO_TITLES.has(chat.title)) {
      continue;
    }

    if (mockMarks(journal, chat.id).pinned) {
      markMockConversation(journal, chat.id, { mark: "pin", pinned: false });
    }

    const idle = chat.activeRun === null && chat.pausedReason === null && chat.queue.length === 0;

    if (!idle) {
      markMockConversation(journal, chat.id, { mark: "snooze", until: null });
    } else if (Date.parse(chat.lastActivityAt) > sunk) {
      sunkCount += 1;
      chat.lastActivityAt = new Date(sunk - sunkCount * MINUTE_MS).toISOString();
    }
  }
}
