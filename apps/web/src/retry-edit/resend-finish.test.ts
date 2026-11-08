import assert from "node:assert/strict";
import { test } from "node:test";

import type { ChatSendResult } from "../composer/composer-send.ts";
import { memoryStorage } from "../send/send-test-kit.ts";
import { finishResend } from "./resend-finish.ts";
import { createUnsentStore } from "./resend-unsent-store.ts";

function rig(result: ChatSendResult) {
  const sent: Array<{ text: string; id: string }> = [];
  const unsent = createUnsentStore(memoryStorage());
  const deps = {
    unsent,
    send: (text: string, id: string): ChatSendResult => {
      sent.push({ text, id });

      return result;
    },
  };

  return { sent, unsent, deps };
}

test("a rewound turn is sent once and nothing is left to send again", () => {
  const { deps, sent, unsent } = rig({ kind: "sent" });
  const id = unsent.begin("c1", "again", null).record.id;

  assert.deepEqual(finishResend(deps, "c1", id, "again"), { kind: "sent" });
  assert.equal(sent.length, 1);
  assert.equal(unsent.list("c1").length, 0);
});

test("a send that fails after the rewind keeps the text and says it was not sent", () => {
  const { deps, unsent } = rig({ kind: "failed", message: "Not sent: still connecting." });
  const id = unsent.begin("c1", "again", null).record.id;
  const outcome = finishResend(deps, "c1", id, "again");

  assert.deepEqual(outcome, { kind: "not_sent", message: "Not sent: still connecting." });
  assert.equal(unsent.list("c1")[0]?.text, "again");
  assert.equal(unsent.list("c1")[0]?.reason, "Not sent: still connecting.");
});

test("the text is stored before the send so a crash cannot lose it", () => {
  const unsent = createUnsentStore(memoryStorage());
  let heldWhenSending: string | null | undefined;
  const deps = {
    unsent,
    send: (): ChatSendResult => {
      heldWhenSending = unsent.list("c1")[0]?.text;

      return { kind: "sent" };
    },
  };

  finishResend(deps, "c1", "some-id", "again");

  assert.equal(heldWhenSending, "again");
});

test("sending again reuses the command id so the server cannot get the text twice", () => {
  const { deps, sent, unsent } = rig({ kind: "failed", message: "Not sent." });
  const id = unsent.begin("c1", "again", null).record.id;

  finishResend(deps, "c1", id, "again");
  finishResend(deps, "c1", id, "again");

  assert.equal(sent[0]?.id, sent[1]?.id);
});

test("changed text is a new message with its own command id", () => {
  const { deps, sent, unsent } = rig({ kind: "failed", message: "Not sent." });
  const id = unsent.begin("c1", "again", null).record.id;

  finishResend(deps, "c1", id, "again");
  finishResend(deps, "c1", id, "again, reworded");

  assert.notEqual(sent[0]?.id, sent[1]?.id);
});

test("two tabs finishing the same recovery send one command, even after one settled", () => {
  const { deps, sent, unsent } = rig({ kind: "sent" });
  const held = unsent.begin("c1", null, null).record;
  const shown = { sendId: held.sendId, text: null };

  finishResend(deps, "c1", held.id, "the server text", shown);
  finishResend(deps, "c1", held.id, "the server text", shown);

  assert.equal(sent[0]?.id, sent[1]?.id);
});

test("the files kept with a record go out with the send", () => {
  const unsent = createUnsentStore(memoryStorage());
  const files = ["01920000-0000-7000-8000-0000000000f1"];
  const id = unsent.begin("c1", "again", null, undefined, undefined, files).record.id;
  let sentWith: readonly string[] | undefined;

  finishResend(
    {
      unsent,
      send: (_text, _id, _retryOf, attachments): ChatSendResult => {
        sentWith = attachments;

        return { kind: "sent" };
      },
    },
    "c1",
    id,
    "again",
  );

  assert.deepEqual(sentWith, files);
});

test("the saved images-as-files choice goes out with the send", () => {
  const unsent = createUnsentStore(memoryStorage());
  const seen: Array<boolean | undefined> = [];
  const deps = {
    unsent,
    send: (
      _text: string,
      _id: string,
      _retryOf?: string,
      _files?: readonly string[],
      extras?: { imagesAsFiles: boolean },
    ): ChatSendResult => {
      seen.push(extras?.imagesAsFiles);

      return { kind: "sent" };
    },
  };
  const held = unsent.begin("c1", "again", null, undefined, undefined, [], { imagesAsFiles: true });

  finishResend(deps, "c1", held.record.id, "again");

  assert.deepEqual(seen, [true]);
});
