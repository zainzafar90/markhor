import assert from "node:assert/strict";
import { test } from "node:test";

import { NO_EXTRAS } from "./send-entry.ts";
import { sendStorageKey } from "./send-record.ts";
import {
  accepted,
  CONVERSATION,
  ENVIRONMENT,
  rejected,
  scriptedApi,
  settle,
} from "./send-test-kit.ts";
import { onlyState, setup } from "./send-outbox-harness.ts";

test("reload resumes a pending send with the stored id and environment", async () => {
  const api = scriptedApi([(body) => accepted(body, true)]);
  const { outbox, storage } = setup(api);
  const commandId = "01920000-0000-7000-8000-00000000a009";
  const record = {
    command_id: commandId,
    conversation_id: CONVERSATION,
    kind: "queue_next",
    text: "from before",
    model: null,
  };

  storage.setItem(sendStorageKey(ENVIRONMENT, commandId), JSON.stringify(record));
  outbox.restore();
  await settle();

  assert.equal(api.calls.length, 1);
  assert.equal(api.calls[0]?.command_id, commandId);
  assert.equal(api.calls[0]?.text, "from before");
  assert.equal(api.calls[0]?.expected_environment_id, ENVIRONMENT);
  assert.equal(storage.items.size, 0);
});

test("corrupt records are shown as broken and never sent", async () => {
  const api = scriptedApi([]);
  const { outbox, storage, clock } = setup(api);
  const commandId = "01920000-0000-7000-8000-00000000a010";
  const extra = {
    command_id: commandId,
    conversation_id: CONVERSATION,
    kind: "queue_next",
    text: "x",
    model: null,
    steer: true,
  };

  storage.setItem(sendStorageKey(ENVIRONMENT, "01920000-0000-7000-8000-00000000a011"), "{not json");
  storage.setItem(sendStorageKey(ENVIRONMENT, commandId), JSON.stringify(extra));
  outbox.restore();
  await clock.advance(60_000);

  assert.equal(api.calls.length, 0);
  assert.deepEqual(
    outbox.entries().map((entry) => entry.kind),
    ["broken", "broken"],
  );
  assert.equal(storage.items.size, 2);

  outbox.discard(
    outbox.entries()[0]?.kind === "broken" ? (outbox.entries()[0]?.storageKey ?? "") : "",
  );
  assert.equal(storage.items.size, 1);
});

test("an accepted event settles a send still waiting for its reply", async () => {
  const reply = Promise.withResolvers<ReturnType<typeof accepted>>();
  const api = scriptedApi([]);
  const { outbox, storage } = setup(api);

  api.submitCommand = () => reply.promise;

  const entry = outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  outbox.settle(entry.command.command_id);
  reply.resolve(accepted(entry.command, false));
  await settle();

  assert.equal(outbox.entries().length, 0);
  assert.equal(storage.items.size, 0);
});

test("environment_mismatch blocks without retrying", async () => {
  const api = scriptedApi([() => rejected(409, "environment_mismatch")]);
  const { outbox, storage, clock } = setup(api);

  outbox.send(CONVERSATION, "hello", ENVIRONMENT);
  await settle();
  await clock.advance(60_000);

  assert.equal(onlyState(outbox), "blocked");
  assert.equal(api.calls.length, 1);
  assert.equal(storage.items.size, 1);
});

test("send again on a full browser keeps the original and reports the failure", async () => {
  const api = scriptedApi([() => rejected(409, "environment_mismatch")]);
  const { outbox, storage } = setup(api);
  const original = outbox.send(CONVERSATION, "keep me", ENVIRONMENT);

  await settle();

  const setItem = storage.setItem;

  storage.setItem = () => {
    throw new Error("QuotaExceededError");
  };

  const result = outbox.sendAgain(original.command.command_id, ENVIRONMENT);

  assert.equal(result.kind, "failed");
  assert.equal(outbox.entries().length, 1, "the original is still shown");
  assert.equal(storage.items.size, 1, "and still saved");
  assert.equal(api.calls.length, 1, "nothing was posted");

  storage.setItem = setItem;

  assert.equal(outbox.sendAgain(original.command.command_id, ENVIRONMENT).kind, "sent");
  assert.equal(outbox.entries().length, 1, "swapped for the replacement");

  const [replacement] = outbox.entries();

  assert.ok(replacement?.kind === "pending");
  assert.notEqual(replacement.command.command_id, original.command.command_id);
});

test("send again keeps retry_of so the server still checks the pause", async () => {
  const api = scriptedApi([() => rejected(409, "environment_mismatch")]);
  const { outbox } = setup(api);
  const retryOf = "01890a5d-ac96-774b-bcce-b302099a8057";
  const original = outbox.send(CONVERSATION, "again", ENVIRONMENT, null, {
    ...NO_EXTRAS,
    retry_of: retryOf,
  });

  await settle();
  outbox.sendAgain(original.command.command_id, ENVIRONMENT);

  const [replacement] = outbox.entries();

  assert.ok(replacement?.kind === "pending");
  assert.equal(replacement.command.retry_of, retryOf);
});
