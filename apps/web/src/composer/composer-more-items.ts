import type { WindowCapture } from "../attachments/use-window-capture.ts";
import { AGENT_SUPPORT, MODE_HINT, MODE_LABEL } from "../controls/agent-controls.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import type { SteerMode } from "../steer/steer-gate.ts";
import { steerModeItems } from "../steer/steer-mode-items.ts";
import type { MenuItem } from "../ui/menu.tsx";

export type ModeChoice = { harness: Harness; mode: ChatSetting };

export type MoreItemInput = {
  modeChoice: ModeChoice | null;
  /* phones only: they have no ArrowUp */
  recall: (() => void) | null;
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

function modeItems(choice: ModeChoice): MenuItem[] {
  const { modes, native } = AGENT_SUPPORT[choice.harness];
  const current = modes.find((mode) => mode === choice.mode.shown) ?? native;

  if (modes.length < 2) {
    return [];
  }

  return modes.map((mode) => ({
    id: `mode:${mode}`,
    label: `Permissions: ${MODE_LABEL[mode]}`,
    hint: MODE_HINT[mode],
    checked: mode === current,
    run: () => choice.mode.choose(mode),
  }));
}

/* one flat list: nothing opens from inside it but the stash */
export function composerMoreItems(input: MoreItemInput): MenuItem[] {
  const items: MenuItem[] = [];

  if (input.plan) {
    items.push(planItem(input.plan));
  }

  if (input.modeChoice) {
    items.push(...modeItems(input.modeChoice));
  }

  if (input.steerMode) {
    items.push(...steerModeItems(input.steerMode, input.flip, " while running"));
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
    id: "machine",
    label: "Runs on",
    hint: input.envLabel,
    disabled: true,
    run: () => undefined,
  });

  return items;
}
