import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const SOURCE = readFileSync(new URL("./details-row.tsx", import.meta.url), "utf8");

function inOrder(parts: string[]): void {
  const order = parts.map((part) => SOURCE.indexOf(part));

  assert.ok(order.every((at) => at >= 0));
  assert.deepEqual(
    order,
    order.toSorted((left, right) => left - right),
  );
}

test("the detail follows the label inside the row text", () => {
  inOrder(["{props.label}", "{props.detail}"]);
});

test("a row reads icon, text, then the action last", () => {
  inOrder(["{props.icon}", "{text}", "{props.action}"]);
});

test("a pressable row keeps the action outside the press target", () => {
  const button = /<button[\s\S]*?<\/button>/.exec(SOURCE)?.[0] ?? "";

  assert.ok(button.includes("{text}"));
  assert.ok(!button.includes("props.action"));
});
