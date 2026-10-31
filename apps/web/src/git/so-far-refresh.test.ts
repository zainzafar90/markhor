import assert from "node:assert/strict";
import { mock, test } from "node:test";

import type { MarkhorEvent } from "../contract/run/event-contract.ts";
import { createSoFarRefresher } from "./so-far-refresh.ts";

function toolResult(
  chat: string | null,
  type: MarkhorEvent["type"] = "run.tool_result",
): MarkhorEvent {
  return {
    environment_id: "e",
    journal_generation: 1,
    seq: 1,
    conversation_id: chat,
    run_id: null,
    command_id: null,
    at: "2026-10-26T00:00:00Z",
    type,
    data: { tool_id: "t", is_error: false, output_preview: "", blob_id: null },
  } as MarkhorEvent;
}

test("a burst of tool results refreshes once now and once at the end of the gap", () => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const seen: string[] = [];
  const onEvent = createSoFarRefresher((chat) => seen.push(chat), 2_000);

  for (let n = 0; n < 15; n += 1) {
    onEvent(toolResult("a"));
    mock.timers.tick(100);
  }

  assert.equal(seen.length, 1);
  mock.timers.tick(5_000);
  assert.equal(seen.length, 2);
  mock.timers.reset();
});

test("each chat has its own gap and other events do nothing", () => {
  mock.timers.enable({ apis: ["setTimeout", "Date"] });

  const seen: string[] = [];
  const onEvent = createSoFarRefresher((chat) => seen.push(chat), 2_000);

  onEvent(toolResult("a"));
  onEvent(toolResult("b"));
  onEvent(toolResult("a", "run.tool_call"));
  onEvent(toolResult(null));
  onEvent(null);

  assert.deepEqual(seen, ["a", "b"]);
  mock.timers.reset();
});
