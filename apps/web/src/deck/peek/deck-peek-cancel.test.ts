import assert from "node:assert/strict";
import { test } from "node:test";

import { QueryClient } from "@tanstack/react-query";

import type { ApiResult } from "../../api/markhor-api.ts";
import type { BlockPage } from "../../contract/run/block-contract.ts";
import { chat, env, NOW } from "../../conversations/sidebar-groups-fixture.ts";
import { summaryRows } from "../../conversations/sidebar-chat-rows.ts";
import { lastExchange } from "./deck-peek-model.ts";
import { peekQuery } from "./deck-peek-queries.ts";

const row = summaryRows(env({ chats: [chat("a", null, new Date(NOW).toISOString())] }), NOW)[0]!;

test("cancelling a peek aborts its request and never fetches an older page", async () => {
  const client = new QueryClient();
  let signal: AbortSignal | undefined;
  let requests = 0;
  let finish!: (value: ApiResult<BlockPage>) => void;
  const options = peekQuery(row, {
    reportUnauthorized() {},
    api: {
      getBlocks: async (_id, _before, requestSignal) => {
        signal = requestSignal;
        requests += 1;

        return new Promise((resolve) => {
          finish = resolve;
        });
      },
    },
  });
  const result = client.fetchQuery(options).catch(() => null);

  try {
    await client.cancelQueries({ queryKey: options.queryKey });
    finish({
      kind: "ok",
      status: 200,
      value: {
        environment_id: "env",
        journal_generation: 1,
        seq: 1,
        blocks: [],
        next_before: 100,
      },
    });
    await result;
    await new Promise((resolve) => setImmediate(resolve));

    assert.equal(signal?.aborted, true);
    assert.equal(requests, 1);
    assert.equal(client.getQueryData(options.queryKey), undefined);
  } finally {
    client.clear();
  }
});

test("last exchange scans unsorted history without sorting either speaker's blocks", () => {
  const blocks: BlockPage["blocks"] = [
    {
      block_id: "a",
      ordinal: 8,
      command_id: null,
      run_id: null,
      kind: "assistant_text",
      text: "Latest",
    },
    {
      block_id: "b",
      ordinal: 2,
      command_id: null,
      run_id: null,
      kind: "assistant_text",
      text: "Old",
    },
  ];
  const history = new Proxy(blocks, {
    get(target, property, receiver) {
      if (property === "filter" || property === "toSorted" || property === "sort") {
        throw new Error("history sorted or copied");
      }

      return Reflect.get(target, property, receiver);
    },
  });

  assert.deepEqual(lastExchange(history), { user: null, agent: "Latest" });
});
