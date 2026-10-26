import type { Harness } from "../contract/harness-contract.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { FanOutTarget } from "./fan-out-target.ts";

export type CompareControls = {
  available: boolean;
  on: boolean;
  start(): void;
  stop(): void;
  add(target: FanOutTarget): void;
};

const MODEL_PREFIX = "model:";

function withCompare(item: MenuItem, harness: Harness, compare: CompareControls): MenuItem {
  if (!item.id.startsWith(MODEL_PREFIX)) {
    return item;
  }

  const id = item.id.slice(MODEL_PREFIX.length);

  return {
    ...item,
    run: () => {
      compare.stop();
      item.run();
    },
    shiftRun: () => compare.add({ harness, model: id === DEFAULT_MODEL ? null : id, effort: null }),
  };
}

export function compareMenuItems(
  items: readonly MenuItem[],
  harness: Harness,
  compare: CompareControls | null,
): MenuItem[] {
  if (compare === null || !compare.available) {
    return [...items];
  }

  const compareRow: MenuItem = {
    id: "compare",
    label: "Compare models",
    hint: "2 to 4 agents",
    checkbox: true,
    checked: compare.on,
    run: compare.on ? compare.stop : compare.start,
  };

  return [...items.map((item) => withCompare(item, harness, compare)), compareRow];
}
