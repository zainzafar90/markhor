import assert from "node:assert/strict";
import { test } from "node:test";

import type { PrReactionSubject } from "../contract/git/pull-request-write-contract.ts";
import { createMockApi } from "./mock-api.ts";

const PROJECT = "01920000-0000-7000-8000-000000001001";
const BUSY = 12;
const HEAD = "c".repeat(40);

test("an edited comment shows its new body on the next read", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const before = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(before.kind === "ok" && before.value.conversation.state === "ready");

  const target = before.value.conversation.data.comments[0];

  assert.ok(target !== undefined);

  const sent = await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "edit_comment", comment_id: target.id, body: "Rewritten." },
  });
  const after = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(sent.kind === "ok" && after.kind === "ok");
  assert.deepEqual(sent.value.changed, ["conversation"]);
  assert.ok(after.value.conversation.state === "ready");
  assert.equal(
    after.value.conversation.data.comments.find((each) => each.id === target.id)?.body,
    "Rewritten.",
  );
});

test("a reaction and auto merge report the parts the server reports", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const react = await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "react", comment_id: "c1", content: "thumbs_up" },
  });
  const auto = await api.writePr(PROJECT, {
    number: BUSY,
    head: HEAD,
    write: { kind: "auto_merge", enabled: true, method: null },
  });

  assert.ok(react.kind === "ok" && auto.kind === "ok");
  assert.deepEqual(react.value.changed, ["conversation"]);
  assert.deepEqual(auto.value.changed, ["header"]);

  const read = await api.getPrDetail(PROJECT, BUSY, false);

  assert.ok(read.kind === "ok");
  assert.equal(read.value.header.auto_merge, true);
});

test("a reaction is added and then removed from the body and a comment", async () => {
  const api = createMockApi({ stepDelayMs: 0 });
  const react = (subject: PrReactionSubject, on: boolean) =>
    api.writePr(PROJECT, {
      number: BUSY,
      head: HEAD,
      write: { kind: "reaction", subject, content: "rocket", on },
    });
  const read = async () => {
    const detail = await api.getPrDetail(PROJECT, BUSY, false);

    assert.ok(detail.kind === "ok" && detail.value.conversation.state === "ready");

    return detail.value.conversation.data;
  };
  const rockets = async () =>
    (await read()).comments[0]?.reactions.filter((each) => each.content === "rocket");

  await react({ kind: "body" }, false);
  assert.deepEqual((await read()).body_reactions, []);

  await react({ kind: "comment", id: "c1" }, true);
  assert.deepEqual(await rockets(), [{ content: "rocket", count: 1, mine: true }]);

  await react({ kind: "comment", id: "c1" }, false);
  assert.deepEqual(await rockets(), []);
});
