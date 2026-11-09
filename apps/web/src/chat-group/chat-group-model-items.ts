import type { Harness } from "../contract/agent/harness-contract.ts";
import { DEFAULT_MODEL } from "../models/model-choices.ts";
import { menuItemModel } from "../models/model-menu-items.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { ChatGroupTarget } from "./chat-group-target.ts";

export type CompareControls = {
  available: boolean;
  on: boolean;
  start(): void;
  stop(): void;
  add(target: ChatGroupTarget): void;
};

function withCompare(
  item: MenuItem,
  agent: { harness: Harness; acpAgent: string | null },
  compare: CompareControls,
): MenuItem {
  const id = menuItemModel(item);

  if (id === null) {
    return item;
  }

  return {
    ...item,
    run: () => {
      compare.stop();
      item.run();
    },
    shiftRun: () =>
      compare.add({
        harness: agent.harness,
        ...(agent.acpAgent !== null && { acpAgent: agent.acpAgent }),
        model: id === DEFAULT_MODEL ? null : id,
        effort: null,
      }),
  };
}

export function compareMenuItems(
  items: readonly MenuItem[],
  harness: Harness,
  compare: CompareControls | null,
  acpAgent: string | null = null,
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

  return [...items.map((item) => withCompare(item, { harness, acpAgent }, compare)), compareRow];
}
