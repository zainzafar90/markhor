import assert from "node:assert/strict";
import { test } from "node:test";

import type { SearchHit } from "../contract/conversation/search-contract.ts";
import type { JumpTarget } from "../transcript/run/transcript-phase.ts";
import { watchFindQuery } from "../find/find-handoff.ts";
import {
  openOwnedHit,
  runOwnedScript,
  type PaletteOwners,
  type PickShell,
} from "./palette-owned-picks.ts";

type FakeServer = {
  key: string;
  jumps: string[];
  sync: { view(conversationId: string): { jumpTo(target: JumpTarget): Promise<void> } };
};

function server(key: string): FakeServer {
  const jumps: string[] = [];

  return {
    key,
    jumps,
    sync: {
      view: (conversationId) => ({
        jumpTo: async (target) => {
          jumps.push(`${conversationId}#${target.ordinal}`);
        },
      }),
    },
  };
}

function owners(servers: FakeServer[], started: string[]): PaletteOwners<FakeServer> {
  return {
    sessionFor: (envKey) => servers.find((candidate) => candidate.key === envKey) ?? null,
    startScript: (owner, conversationId, name) => {
      started.push(`${owner.key}:${conversationId}:${name}`);
    },
  };
}

function shell(opened: string[]): PickShell {
  return {
    panelOpen: true,
    toChat: () => {},
    open: (id) => opened.push(id),
    togglePanel: () => {},
  };
}

const HIT: SearchHit = {
  conversation_id: "paired-chat",
  block_id: "block",
  ordinal: 7,
  kind: "user_text",
  snippet: "match",
};

test("a search hit from another server opens and jumps on that server, not the current one", () => {
  const home = server("home");
  const paired = server("paired");
  const opened: string[] = [];

  openOwnedHit(owners([home, paired], []), shell(opened), "paired", HIT, "match");

  assert.deepEqual(opened, ["paired-chat"]);
  assert.deepEqual(paired.jumps, ["paired-chat#7"]);
  assert.deepEqual(home.jumps, []);
});

test("a search hit hands the palette query to the chat's find", () => {
  const got: string[] = [];

  openOwnedHit(
    owners([server("home")], []),
    shell([]),
    "home",
    { ...HIT, conversation_id: "q" },
    "needle",
  );
  watchFindQuery("q", (query) => got.push(query))();

  assert.deepEqual(got, ["needle"]);
});

test("a script pick from another server starts on that server, not the current one", () => {
  const started: string[] = [];

  runOwnedScript(owners([server("home"), server("paired")], started), shell([]), {
    envKey: "paired",
    conversationId: "paired-chat",
    name: "check",
  });

  assert.deepEqual(started, ["paired:paired-chat:check"]);
});

test("a pick from a server that is gone opens nothing and starts nothing", () => {
  const started: string[] = [];
  const opened: string[] = [];

  openOwnedHit(owners([], started), shell(opened), "gone", HIT, "match");
  runOwnedScript(owners([], started), shell(opened), {
    envKey: "gone",
    conversationId: "chat",
    name: "check",
  });

  assert.deepEqual([opened, started], [[], []]);
});
