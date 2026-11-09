import assert from "node:assert/strict";
import { test } from "node:test";

import { revealCodeFences } from "./find-code-reveal.ts";

test("stepping to a row expands collapsed code before locating the match", () => {
  let clicks = 0;

  assert.equal(
    revealCodeFences({
      querySelectorAll: () => [
        {
          click: () => {
            clicks += 1;
          },
        },
      ],
    }),
    true,
  );
  assert.equal(clicks, 1);
  assert.equal(revealCodeFences({ querySelectorAll: () => [] }), false);
});

test("stepping to a row also mounts its windowed Markdown blocks", () => {
  const asked: string[] = [];

  revealCodeFences({
    querySelectorAll: (selector) => {
      asked.push(selector);

      return [];
    },
  });

  assert.ok(asked.every((selector) => selector.includes(".md-window-more")));
});
