import type { WindowCapture } from "../attachments/use-window-capture.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { steerModeItems } from "../steer/steer-mode-items.ts";
import type { MenuItem } from "../ui/menu.tsx";

export type MoreItemInput = {
  envLabel: string;
  plan: ChatSetting | null;
  steerMode: SteerMode | null;
  /* the flip shortcut's key names, null when unbound */
  flip: string | null;
  capture: WindowCapture;
  openStash(): void;
};

function planItem(plan: ChatSetting): MenuItem {
  const on = plan.shown === "on";

  return {
    id: "plan",
    label: "Plan mode",
    hint: "plans, no edits",
    checked: on,
    checkbox: true,
    run: () => plan.choose(on ? "off" : "on"),
  };
}

/* one flat list: nothing opens from inside it but the stash */
export function composerMoreItems(input: MoreItemInput): MenuItem[] {
  const items: MenuItem[] = [];

  if (input.plan) {
    items.push(planItem(input.plan));
  }

  if (input.steerMode) {
    items.push(...steerModeItems(input.steerMode, input.flip, " while running"));
  }

  items.push({ id: "stash", label: "Stashed drafts…", run: input.openStash });

  if (input.capture.supported) {
    items.push({
      id: "screenshot",
      label: "Screenshot a window",
      disabled: input.capture.busy,
      run: input.capture.capture,
    });
  }

  items.push({
    id: "machine",
    label: "Runs on",
    hint: input.envLabel,
    disabled: true,
    run: () => undefined,
  });

  return items;
}
