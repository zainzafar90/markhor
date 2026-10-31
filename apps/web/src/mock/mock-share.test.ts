import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShareExport, ShareRequest } from "../contract/transfer/share-contract.ts";
import { DEFAULT_INCLUDE } from "../share/share-options.ts";
import { createMockApi } from "./mock-api.ts";
import { seedConversation } from "./mock-seed.ts";

const SECRET = "sk-ant-api03-abcdefghijklmnopqrstuvwx";

function request(overrides: Partial<ShareRequest> = {}): ShareRequest {
  return {
    format: "markdown",
    include: DEFAULT_INCLUDE,
    utc_offset_minutes: 0,
    preview: false,
    ...overrides,
  };
}

async function exported(chat: string, api: ReturnType<typeof createMockApi>, req: ShareRequest) {
  const reply = await api.exportChat(chat, req);

  assert.ok(reply.kind === "ok", JSON.stringify(reply));

  return reply.value;
}

function markdownOf(result: ShareExport): string {
  assert.equal(result.body.kind, "markdown");

  return result.body.kind === "markdown" ? result.body.text : "";
}

function seeded() {
  const api = createMockApi({ stepDelayMs: 1 });
  const chat = seedConversation(api, "Queue chat", [
    { prompt: `use ${SECRET} now`, reply: "Done.", tool: true },
    { prompt: "second question", reply: "Second answer." },
  ]);

  return { api, chat };
}

test("the mock hides a seeded key and counts it", async () => {
  const { api, chat } = seeded();
  const result = await exported(chat, api, request());
  const text = markdownOf(result);

  assert.doesNotMatch(text, /sk-ant/);
  assert.match(text, /\[redacted\]/);
  assert.equal(result.hidden, 1);
});

test("the mock answers in the format asked and keeps the tool step to a line", async () => {
  const { api, chat } = seeded();
  const markdown = await exported(chat, api, request());
  const html = await exported(chat, api, request({ format: "html" }));

  assert.match(markdownOf(markdown), /^# Queue chat\n/);
  assert.equal(html.body.kind, "items");
  assert.equal(html.bytes, markdown.bytes);
  assert.match(markdownOf(markdown), /- (Used Glob|Ran )/);
});

test("the mock cuts a range to whole turns", async () => {
  const { api, chat } = seeded();
  const all = await exported(chat, api, request());
  const second = api.server.journal.conversations
    .get(chat)
    ?.blocks.find((block) => block.kind === "user_text" && block.text === "second question");

  assert.ok(second);

  const ranged = await exported(chat, api, request({ from_ordinal: second.ordinal }));

  assert.equal(all.turns, 2);
  assert.equal(ranged.turns, 1);
  assert.match(markdownOf(ranged), /second question/);
  assert.doesNotMatch(markdownOf(ranged), /use \[redacted\]/);
});

test("the mock refuses an unknown chat", async () => {
  const { api } = seeded();
  const reply = await api.exportChat("00000000-0000-7000-8000-000000000000", request());

  assert.equal(reply.kind, "rejected");
});
