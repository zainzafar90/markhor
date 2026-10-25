import type { ReactElement } from "react";

import { ControlMenu } from "../controls/control-menu.tsx";
import { deviceStorage } from "../markdown/code-run-setting.ts";
import type { MenuItem } from "../ui/menu.tsx";
import type { SteerMode } from "./steer-gate.ts";
import { saveSteerMode } from "./steer-mode.ts";

const HINT: Record<SteerMode, string> = {
  queue: "Enter queues the message; Mod+Enter steers the running turn",
  steer: "Enter steers the running turn; Mod+Enter queues the message",
};

/* per device: "While the agent runs" */
export function SteerModeControl(props: { mode: SteerMode }): ReactElement {
  const items: MenuItem[] = (["queue", "steer"] as const).map((mode) => ({
    id: `steer-mode:${mode}`,
    label: mode === "queue" ? "Queue" : "Steer",
    hint: HINT[mode],
    checked: mode === props.mode,
    run: () => {
      if (!saveSteerMode(deviceStorage(), mode)) {
        console.warn("zenro: steer setting not saved");
      }
    },
  }));

  return (
    <ControlMenu
      label="While the agent runs"
      shown={props.mode === "queue" ? "Queue" : "Steer"}
      title={`While the agent runs: ${HINT[props.mode]}`}
      items={items}
      busy={false}
    />
  );
}
