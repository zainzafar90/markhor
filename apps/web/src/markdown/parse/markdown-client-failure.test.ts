import assert from "node:assert/strict";
import { test } from "node:test";

import { createMarkdownClient } from "./markdown-client.ts";
import type { ParseOutcome, WorkerLink } from "./markdown-worker-link.ts";

test("a failed parse reaches the slot's failure callback at once", () => {
  const dones: Array<(outcome: ParseOutcome) => void> = [];
  const link: WorkerLink = {
    parse: (_input, done) => dones.push(done),
    restarts: () => 0,
  };
  const client = createMarkdownClient({ link });
  const failures: string[] = [];

  client.render(
    "txt:fail",
    { text: "a", streaming: false },
    () => {},
    (message) => failures.push(message),
  );
  dones[0]?.({ kind: "failed", message: "worker crashed" });

  assert.deepEqual(failures, ["worker crashed"]);
});
