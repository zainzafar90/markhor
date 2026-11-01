import assert from "node:assert/strict";
import { test } from "node:test";

import { previewMoreItems, type PreviewMoreProps } from "./preview-more-items.ts";

const NOTHING = () => undefined;

function props(over: Partial<PreviewMoreProps>): PreviewMoreProps {
  return {
    servers: [{ port: 5173, label: "vite" }],
    openPort: 5173,
    width: "full",
    phone: false,
    canPopOut: false,
    onOpenServer: NOTHING,
    onWidth: NOTHING,
    onCopy: NOTHING,
    onPopOut: NOTHING,
    onClose: NOTHING,
    ...over,
  };
}

function ids(over: Partial<PreviewMoreProps>): string[] {
  return previewMoreItems(props(over)).map((item) => item.id);
}

test("the open server and width carry the check", () => {
  const checked = previewMoreItems(props({ width: "tablet" }))
    .filter((item) => item.checked === true)
    .map((item) => item.id);

  assert.deepEqual(checked, ["server-5173", "width-tablet"]);
});

test("a phone gets no width choices and pop out needs the desktop app", () => {
  assert.ok(!ids({ phone: true }).some((id) => id.startsWith("width-")));
  assert.ok(!ids({}).includes("pop"));
  assert.ok(ids({ canPopOut: true }).includes("pop"));
});
