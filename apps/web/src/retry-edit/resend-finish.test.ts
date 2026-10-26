import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatSendResult } from "../composer/composer-send.ts";
import { finishResend } from "./resend-finish.ts";
import type { SettingStorage } from "../markdown/code-run-setting.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

function storage(): SettingStorage {
  const data = new Map<string, string>();

  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

function rig(result: ChatSendResult) {
  const sent: string[] = [];
  const unsent = createUnsentStore(storage());

  return {
    sent,
    unsent,
    finish: (text: string) =>
      finishResend(
        {
          unsent,
          send: (body) => {
            sent.push(body);
            return result;
          },
        },
        "c1",
        text,
      ),
  };
}

test("a rewound turn is sent once and nothing is left to send again", () => {
  const { finish, sent, unsent } = rig({ kind: "sent" });

  assert.deepEqual(finish("again"), { kind: "sent" });
  assert.deepEqual(sent, ["again"]);
  assert.equal(unsent.read("c1"), null);
});

test("a send that fails after the rewind keeps the text and says it was not sent", () => {
  const { finish, sent, unsent } = rig({ kind: "failed", message: "Not sent: still connecting." });

  assert.deepEqual(finish("again"), { kind: "not_sent", message: "Not sent: still connecting." });
  assert.deepEqual(sent, ["again"]);
  assert.equal(unsent.read("c1")?.text, "again");
  assert.equal(unsent.read("c1")?.reason, "Not sent: still connecting.");
});

test("the text is stored before the send so a crash cannot lose it", () => {
  const unsent = createUnsentStore(storage());
  let heldWhenSending: string | undefined;

  finishResend(
    {
      unsent,
      send: () => {
        heldWhenSending = unsent.read("c1")?.text;
        return { kind: "sent" };
      },
    },
    "c1",
    "again",
  );

  assert.equal(heldWhenSending, "again");
});
