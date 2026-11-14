import type { WindowCapture } from "../attachments/use-window-capture.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { steerModeItems } from "../steer/steer-mode-items.ts";
import type { PlanToggle } from "../controls/plan-toggle.ts";
import type { MenuItem } from "../ui/menu.tsx";

type MoreItemInput = {
  /* phones only: they have no ArrowUp */
  recall: (() => void) | null;
  envLabel: string;
  steerMode: SteerMode | null;
  /* null: this agent has no plan mode */
  plan: PlanToggle | null;
  /* the flip shortcut's key names, null when unbound */
  flip: string | null;
  capture: WindowCapture;
  openStash(): void;
  imagesAsFiles: { on: boolean; set(next: boolean): void };
};

/* flat list: only the stash opens inside */
export function composerMoreItems(input: MoreItemInput): MenuItem[] {
  const items: MenuItem[] = [];

  if (input.steerMode) {
    items.push(...steerModeItems(input.steerMode, input.flip, " while running"));
  }

  if (input.plan) {
    items.push({
      id: "plan-mode",
      label: "Plan mode",
      checked: input.plan.on,
      checkbox: true,
      disabled: input.plan.busy,
      run: input.plan.toggle,
    });
  }

  items.push({ id: "stash", label: "Stashed drafts…", run: input.openStash });

  if (input.recall) {
    items.push({ id: "recall", label: "Recall an earlier message", run: input.recall });
  }

  if (input.capture.supported) {
    items.push({
      id: "screenshot",
      label: "Screenshot a window",
      disabled: input.capture.busy,
      run: input.capture.capture,
    });
  }

  items.push({
    id: "images-as-files",
    label: "Send as saved paths",
    checked: input.imagesAsFiles.on,
    checkbox: true,
    run: () => input.imagesAsFiles.set(!input.imagesAsFiles.on),
  });

  items.push({
    id: "machine",
    label: "Runs on",
    hint: input.envLabel,
    disabled: true,
    run: () => undefined,
  });

  return items;
}
