import assert from "node:assert/strict";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

import { counterText, lastTodoSnapshot } from "./scenario-todos.ts";

function finished(text: string | null): unknown {
  const count = text === null ? null : { textContent: text };

  return runInNewContext(`(${lastTodoSnapshot.toString()})()`, {
    document: {
      querySelector: (selector: string) => (selector === ".todo-count" ? count : null),
    },
  });
}

test("S16 recognizes the last snapshot in the desktop plan counter", () => {
  assert.equal(finished("98 of 100"), true);
});

test("S16 keeps waiting for intermediate counts and other totals", () => {
  for (const text of ["0 of 100", "96 of 100", "98 of 99", "100 of 100"]) {
    assert.equal(finished(text), false);
  }
});

test("S16 keeps waiting when the plan counter is absent", () => {
  assert.equal(finished(null), false);
});

function counter(state: Window["markhorTodos"]): unknown {
  return runInNewContext(`(${counterText.toString()})()`, { window: { markhorTodos: state } });
}

test("S16 accepts snapshots with all 100 rows open throughout", () => {
  const state = { changes: 50, last: "98 of 100", minRows: 100 };

  assert.deepEqual(counter(state), state);
});

test("S16 rejects a run that folded rows during a snapshot", () => {
  assert.throws(
    () => counter({ changes: 50, last: "98 of 100", minRows: 3 }),
    /expected 100 open rows throughout, saw 3/,
  );
});

test("S16 rejects a run whose counter was not armed", () => {
  assert.throws(() => counter(undefined), /armCounter did not run/);
});
