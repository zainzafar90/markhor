import type { GitStatusReply } from "../contract/git/git-status-contract.ts";
import { shipActions, type ShipActionId } from "../git/ship-actions.ts";
import { syncActions, type SyncActionId } from "../git/sync/sync-actions.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { stepActionId, type ShipStep } from "./next-ship-step.ts";

export type Tray = "none" | "merge" | "branch";

const LABEL: Partial<Record<ShipActionId, string>> = { pr: "Create PR", merge: "Merge PR…" };

export type MenuArgs = {
  status: GitStatusReply;
  envLabel: string;
  online: boolean;
  busy: boolean;
  canSwitch: boolean;
  step: ShipStep | null;
  press(id: ShipActionId | SyncActionId): void;
  openPr(): void;
  openTray(tray: Tray): void;
};

/* the pill may be busy with another step */
function viewPrItem(args: MenuArgs): MenuItem | null {
  const { pr } = args.status;

  if (pr === null || args.step?.kind === "open_pr") {
    return null;
  }

  return { id: "view_pr", label: `View PR #${pr.number}`, run: args.openPr };
}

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

  const viewPr = viewPrItem(args);

  if (viewPr !== null) {
    items.unshift(viewPr);
  }

  for (const each of syncActions(args.status)) {
    items.push({
      id: each.id,
      label: each.label,
      hint: each.reason ?? undefined,
      disabled: each.reason !== null || args.busy || !args.online,
      run: () => args.press(each.id),
    });
  }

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
