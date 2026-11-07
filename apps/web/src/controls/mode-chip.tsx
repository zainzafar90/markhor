import { useState, type ReactElement } from "react";

import { ModeIcon } from "../art/mode-icons.tsx";
import { PERMISSION_MODES } from "../contract/agent/agent-controls-contract.ts";
import type { Harness } from "../contract/agent/harness-contract.ts";
import type { ChatSetting } from "../models/use-chat-setting.ts";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import type { MenuItem } from "../ui/menu.tsx";
import { AGENT_SUPPORT, MODE_HINT, MODE_LABEL, MODE_SHORT, modeIcon } from "./agent-controls.ts";
import { ControlMenu } from "./control-menu.tsx";

function modeItems(harness: Harness, setting: ChatSetting, current: string): MenuItem[] {
  const { modes, native } = AGENT_SUPPORT[harness];

  return modes.map((mode) => ({
    id: `mode:${mode}`,
    label: mode === native ? `${MODE_LABEL[mode]} (default)` : MODE_LABEL[mode],
    icon: <ModeIcon name={modeIcon(mode)} size={14} />,
    hint: MODE_HINT[mode],
    checked: mode === current,
    run: () => setting.choose(mode),
  }));
}

/* always shown; one mode means nothing to pick */
export function ModeChip(props: { harness: Harness; mode: ChatSetting }): ReactElement {
  const support = AGENT_SUPPORT[props.harness];
  const current = PERMISSION_MODES.find((mode) => mode === props.mode.shown) ?? support.native;
  const [open, setOpen] = useState(false);
  const picks = support.modes.length > 1;

  useActionHotkey("composer.mode", picks ? () => setOpen(true) : null);

  const icon = <ModeIcon name={modeIcon(current)} size={13} />;

  if (!picks) {
    return (
      <span className="control-static mode-chip" title={MODE_HINT[current]}>
        {icon}
        <span className="mode-chip-label">{MODE_SHORT[current]}</span>
      </span>
    );
  }

  return (
    <ControlMenu
      label="Permissions"
      shown={MODE_SHORT[current]}
      spoken={MODE_LABEL[current]}
      title={`${MODE_LABEL[current]}: ${MODE_HINT[current]}`}
      icon={icon}
      items={modeItems(props.harness, props.mode, current)}
      busy={props.mode.change.kind === "saving"}
      open={open}
      onOpenChange={setOpen}
    />
  );
}
