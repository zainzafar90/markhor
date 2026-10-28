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
