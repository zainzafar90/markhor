import assert from "node:assert/strict";
import { afterEach, it } from "node:test";

import { armLabelProbe } from "./page-activity.ts";

const scope = globalThis as unknown as Record<string, unknown>;

afterEach(() => {
  delete scope["window"];
  delete scope["document"];
  delete scope["MutationObserver"];
});

it("arming the label probe again disconnects the previous observer", () => {
  const live = new Set<object>();

  scope["window"] = scope;
  scope["document"] = { body: {}, querySelector: () => null };
  scope["MutationObserver"] = class {
    observe(): void {
      live.add(this);
    }
    disconnect(): void {
      live.delete(this);
    }
  };

  armLabelProbe();
  armLabelProbe();
  armLabelProbe();

  assert.equal(live.size, 1);
});
