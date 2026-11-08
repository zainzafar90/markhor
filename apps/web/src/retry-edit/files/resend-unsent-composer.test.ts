import assert from "node:assert/strict";
import { test } from "node:test";

import { putInComposer, singleFlight } from "./resend-unsent-composer.ts";

const unsent = { text: "words", attachments: ["a"], imagesAsFiles: true };

function rig(fail: "none" | "files" | "choice" | "text" = "none") {
  const calls: string[] = [];
  const deps = {
    restoreFiles: async () => {
      calls.push("files");

      return fail === "files"
        ? ({ kind: "failed", message: "no files" } as const)
        : ({ kind: "restored" } as const);
    },
    keepChoice: () => {
      calls.push("choice");

      return fail === "choice"
        ? ({ kind: "failed", error: "full" } as const)
        : { kind: "saved" as const };
    },
    insertText: () => {
      calls.push("text");

      return fail === "text"
        ? ({ kind: "failed", error: "full" } as const)
        : { kind: "inserted" as const };
    },
  };

  return { deps, calls };
}

test("files, choice and text are all restored", async () => {
  const { deps, calls } = rig();

  assert.deepEqual(await putInComposer(deps, unsent), { kind: "restored" });
  assert.deepEqual(calls, ["files", "choice", "text"]);
});

for (const fail of ["files", "choice", "text"] as const) {
  test(`a failed ${fail} write is reported so the record stays`, async () => {
    const { deps } = rig(fail);
    const result = await putInComposer(deps, unsent);

    assert.equal(result.kind, "failed");
  });
}

test("the choice is left alone when the send did not use it", async () => {
  const { deps, calls } = rig();

  await putInComposer(deps, { ...unsent, imagesAsFiles: false });

  assert.deepEqual(calls, ["files", "text"]);
});

test("a second run while one is going does not start", async () => {
  const once = singleFlight<string>();
  let runs = 0;
  const task = async (): Promise<string> => {
    runs += 1;
    await Promise.resolve();

    return "done";
  };
  const first = once(task);
  const second = once(task);

  assert.equal(await second, null);
  assert.equal(await first, "done");
  assert.equal(runs, 1);
  assert.equal(await once(task), "done");
});
