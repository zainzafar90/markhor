import type { ReactElement } from "react";

import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { shipActions, type ShipActionId } from "../git/ship-actions.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { DetailsMenu } from "./details-menu.tsx";
import { stepActionId, type ShipStep } from "./next-ship-step.ts";

export type Tray = "none" | "merge" | "branch";

const LABEL: Partial<Record<ShipActionId, string>> = { pr: "Create PR", merge: "Merge PR…" };

type MenuArgs = {
  status: GitStatusReply;
  envLabel: string;
  online: boolean;
  busy: boolean;
  canSwitch: boolean;
  step: ShipStep | null;
  press(id: ShipActionId): void;
  openTray(tray: Tray): void;
};

export function changesMenuItems(args: MenuArgs): MenuItem[] {
  const skip = args.step === null ? null : stepActionId(args.step);
  const items: MenuItem[] = shipActions(args.status, args)
    .filter((each) => each.id !== skip)
    .map((each) => ({
      id: each.id,
      label: LABEL[each.id] ?? each.label,
      hint: each.reason ?? undefined,
      disabled: each.reason !== null || args.busy,
      run: () => (each.id === "merge" ? args.openTray("merge") : args.press(each.id)),
    }));

  if (args.canSwitch) {
    items.push({
      id: "branch",
      label: "Switch or create branch…",
      disabled: args.busy || !args.online,
      run: () => args.openTray("branch"),
    });
  }

  return items;
}

export function ChangesMoreMenu(props: MenuArgs): ReactElement {
  return <DetailsMenu label="More changes actions" items={changesMenuItems(props)} />;
}
