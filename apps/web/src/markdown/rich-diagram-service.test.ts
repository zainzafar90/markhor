import assert from "node:assert/strict";
import { test } from "node:test";

import type { DiagramResult, Drawing, FrameClient } from "./rich-diagram-frame-client.ts";
import { createDiagramService } from "./rich-diagram-service.ts";
import type { DiagramTheme } from "./rich-diagram-protocol.ts";

const LIGHT: DiagramTheme = { signature: "light", dark: false, vars: {} };

const DARK: DiagramTheme = { signature: "dark", dark: true, vars: {} };

function drawn(svg = "<svg></svg>"): DiagramResult {
  return { kind: "drawn", svg, width: null };
}

type Call = {
  source: string;
  theme: DiagramTheme;
  finish(result: DiagramResult): void;
  cancelled: boolean;
};

function fake() {
  const calls: Call[] = [];
  const client: FrameClient = {
    draw(source, theme): Drawing {
      const call: Call = { source, theme, finish: () => undefined, cancelled: false };
      const result = new Promise<DiagramResult>((resolve) => {
        call.finish = resolve;
      });

      calls.push(call);

      return {
        result,
        cancel: () => {
          call.cancelled = true;
          call.finish({ kind: "cancelled" });
        },
      };
    },
  };

  return { calls, client };
}

test("a drawn diagram is cached per source and theme, so a remount costs no render", async () => {
  const { calls, client } = fake();
  const service = createDiagramService({ client, budgetBytes: 1_000_000 });
  const first = service.draw("A", LIGHT);

  calls[0]?.finish(drawn());
  await first.result;

  assert.deepEqual(service.peek("A", LIGHT), drawn());
  assert.deepEqual(await service.draw("A", LIGHT).result, drawn());
  assert.equal(calls.length, 1);
});

test("a theme change draws again and drops the old theme's pictures", async () => {
  const { calls, client } = fake();
  const service = createDiagramService({ client, budgetBytes: 1_000_000 });
  const light = service.draw("A", LIGHT);

  calls[0]?.finish(drawn());
  await light.result;

  const dark = service.draw("A", DARK);

  calls[1]?.finish(drawn("<svg id='d'></svg>"));
  await dark.result;

  assert.equal(calls.length, 2);
  assert.equal(service.peek("A", LIGHT), undefined);
  assert.notEqual(service.peek("A", DARK), undefined);
});

test("two askers for one diagram share a render, and it is cancelled only when both leave", async () => {
  const { calls, client } = fake();
  const service = createDiagramService({ client, budgetBytes: 1_000_000 });
  const first = service.draw("A", LIGHT);
  const second = service.draw("A", LIGHT);

  assert.equal(calls.length, 1);
  first.cancel();
  assert.equal(calls[0]?.cancelled, false);
  second.cancel();
  assert.equal(calls[0]?.cancelled, true);
  assert.deepEqual(await first.result, { kind: "cancelled" });
});

test("a diagram's own failure is remembered but an engine failure is retried", async () => {
  const { calls, client } = fake();
  const service = createDiagramService({ client, budgetBytes: 1_000_000 });
  const bad = service.draw("bad", LIGHT);

  calls[0]?.finish({ kind: "failed", reason: "Parse error", transient: false });
  await bad.result;
  await service.draw("bad", LIGHT).result;
  assert.equal(calls.length, 1);

  const flaky = service.draw("flaky", LIGHT);

  calls[1]?.finish({ kind: "failed", reason: "no start", transient: true });
  await flaky.result;
  void service.draw("flaky", LIGHT);
  assert.equal(calls.length, 3);
});

test("the cache evicts the oldest picture past its byte budget", async () => {
  const { calls, client } = fake();
  const service = createDiagramService({ client, budgetBytes: 3_000 });

  for (const source of ["A", "B", "C"]) {
    const drawing = service.draw(source, LIGHT);

    calls.at(-1)?.finish(drawn(`<svg>${"x".repeat(600)}</svg>`));
    await drawing.result;
  }

  assert.equal(service.peek("A", LIGHT), undefined);
  assert.notEqual(service.peek("C", LIGHT), undefined);
});
