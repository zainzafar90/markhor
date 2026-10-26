import type { ReactElement } from "react";

import { IS_MAC } from "../palette/use-palette-hotkey.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { comboLabel } from "../shortcuts/shortcut-label.ts";
import { Tooltip } from "../ui/tooltip.tsx";
import { WaveIcon } from "./voice-icons.tsx";
import type { VoiceController, VoicePhase } from "./voice-mode-types.ts";

function labelOf(active: boolean, blocked: string | null, combo: Combo | null): string {
  if (active) {
    return "End voice mode";
  }

  if (blocked !== null) {
    return `Voice mode is off: ${blocked}`;
  }

  const keys = combo ? ` (${comboLabel(combo, IS_MAC ? "mac" : "other")})` : "";

  return `Talk with this chat${keys}`;
}

function buttonClass(active: boolean, blocked: string | null): string {
  if (active) {
    return "icon-button voice-mode-on";
  }

  return blocked === null ? "icon-button" : "icon-button voice-mode-blocked";
}

/* a blocked button stays focusable and says why when pressed */
export function VoiceModeButton(props: {
  voice: VoiceController;
  phase: VoicePhase;
  blocked: string | null;
  combo: Combo | null;
}): ReactElement {
  const { voice, phase, blocked } = props;
  const active = phase !== "off";
  const label = labelOf(active, blocked, props.combo);

  return (
    <Tooltip label={label}>
      <button
        type="button"
        className={buttonClass(active, blocked)}
        data-testid="voice-mode-button"
        aria-label={active ? "End voice mode" : "Voice mode"}
        aria-pressed={active}
        aria-disabled={!active && blocked !== null ? true : undefined}
        aria-description={!active && blocked !== null ? blocked : undefined}
        onClick={() => (active ? voice.end("user") : voice.start())}
      >
        <WaveIcon size={16} />
      </button>
    </Tooltip>
  );
}
