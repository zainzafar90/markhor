import type { ReactElement } from "react";

import { ControlMenu } from "../controls/control-menu.tsx";
import { useShortcutHint } from "../shortcuts/use-shortcut-hint.ts";
import type { SteerMode } from "./steer-gate.ts";
import { steerModeItems } from "./steer-mode-items.ts";

/* per device: "While the agent runs" */
export function SteerModeControl(props: { mode: SteerMode }): ReactElement {
  const flip = useShortcutHint("composer.flip")?.cap ?? null;

  return (
    <ControlMenu
      label="While the agent runs"
      shown={props.mode === "queue" ? "Queue" : "Steer"}
      items={steerModeItems(props.mode, flip, "")}
      busy={false}
    />
  );
}
