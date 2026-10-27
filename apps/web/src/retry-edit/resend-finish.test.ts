import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatSendResult } from "../composer/composer-send.ts";
import { finishResend } from "./resend-finish.ts";
import type { SettingStorage } from "../settings/device-storage.ts";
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
  let heldWhenSending: string | null | undefined;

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

test("sending again reuses the command id so the server cannot get the text twice", () => {
  const unsent = createUnsentStore(storage());
  const ids: string[] = [];
  const deps = {
    unsent,
    send: (_text: string, commandId: string): ChatSendResult => {
      ids.push(commandId);

      return { kind: "failed", message: "Not sent: still connecting." };
    },
  };

  finishResend(deps, "c1", "again");
  finishResend(deps, "c1", "again");

  assert.equal(ids.length, 2);
  assert.equal(ids[0], ids[1]);
});

test("changed text is a new message with its own command id", () => {
  const unsent = createUnsentStore(storage());
  const ids: string[] = [];
  const deps = {
    unsent,
    send: (_text: string, commandId: string): ChatSendResult => {
      ids.push(commandId);

      return { kind: "failed", message: "Not sent: still connecting." };
    },
  };

  finishResend(deps, "c1", "again");
  finishResend(deps, "c1", "again, reworded");

  assert.notEqual(ids[0], ids[1]);
});
