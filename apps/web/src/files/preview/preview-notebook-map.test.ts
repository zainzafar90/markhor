import assert from "node:assert/strict";
import { test } from "node:test";

import { MAX_CELLS, mapNotebook, type NotebookResult } from "./preview-notebook-map.ts";

function cells(result: NotebookResult) {
  assert.equal(result.kind, "ok");

  return result.kind === "ok" ? result.notebook.cells : [];
}

test("markdown and code cells keep their source, joined from lines", () => {
  const result = mapNotebook(
    JSON.stringify({
      cells: [
        { cell_type: "markdown", source: ["# Title\n", "text"] },
        { cell_type: "code", source: "print(1)", execution_count: 3, outputs: [] },
      ],
    }),
  );
  const [first, second] = cells(result);

  assert.equal(first?.source, "# Title\ntext");
  assert.equal(second?.kind, "code");
  assert.equal(second?.count, 3);
});

test("stream and error outputs become text, without colour codes", () => {
  const [cell] = cells(
    mapNotebook(
      JSON.stringify({
        cells: [
          {
            cell_type: "code",
            source: "",
            outputs: [
              { output_type: "stream", name: "stdout", text: ["hi\n"] },
              {
                output_type: "error",
                ename: "E",
                evalue: "v",
                traceback: ["\u001b[31mboom\u001b[0m"],
              },
            ],
          },
        ],
      }),
    ),
  );

  assert.deepEqual(cell?.outputs, [
    { kind: "text", text: "hi\n" },
    { kind: "text", text: "boom" },
  ]);
});

test("png outputs become data urls and html stays as text", () => {
  const [cell] = cells(
    mapNotebook(
      JSON.stringify({
        cells: [
          {
            cell_type: "code",
            source: "",
            outputs: [
              {
                output_type: "display_data",
                data: { "image/png": "iVBO\nRw0=", "text/plain": "x" },
              },
              { output_type: "display_data", data: { "text/html": "<script>alert(1)</script>" } },
              { output_type: "display_data", data: { "application/javascript": "x" } },
              { output_type: "display_data", data: { "image/png": "<svg onload=x>" } },
            ],
          },
        ],
      }),
    ),
  );

  assert.deepEqual(cell?.outputs, [
    { kind: "image", src: "data:image/png;base64,iVBORw0=" },
    { kind: "text", text: "<script>alert(1)</script>" },
    { kind: "text", text: "[application/javascript output not shown]" },
    { kind: "text", text: "[image/png output not shown]" },
  ]);
});

test("cells past the cap are counted, not mapped", () => {
  const raw = Array.from({ length: MAX_CELLS + 2 }, () => ({ cell_type: "raw", source: "" }));
  const result = mapNotebook(JSON.stringify({ cells: raw }));

  assert.equal(result.kind === "ok" && result.notebook.moreCells, 2);
});

test("bad json and non-notebooks are errors", () => {
  assert.equal(mapNotebook("{").kind, "error");
  assert.equal(mapNotebook('{"a":1}').kind, "error");
  assert.equal(mapNotebook("[]").kind, "error");
});
