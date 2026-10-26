import { useId, type ReactElement } from "react";

import { actionById, defaultCombo, type Action, type ActionId } from "./shortcut-actions.ts";
import { sameCombo, type Combo, type Platform } from "./shortcut-combo.ts";
import { comboLabel } from "./shortcut-label.ts";
import { currentShortcutEnv, useShortcutBindings } from "./use-shortcut-bindings.ts";
import { useShortcutRecording } from "./use-shortcut-recording.ts";
import "../styles/shortcut-picker.css";

function chipText(recording: boolean, combo: Combo | null, platform: Platform): string {
  if (recording) {
    return "Press keys…";
  }

  return combo ? comboLabel(combo, platform) : "Unassigned";
}

function isChanged(combo: Combo | null, action: Action, platform: Platform): boolean {
  const fallback = defaultCombo(action, platform);

  if (combo === null || fallback === null) {
    return combo !== fallback;
  }

  return !sameCombo(combo, fallback);
}

/* one chip: click, press keys, checked before it saves */
export function ShortcutPicker(props: { id: ActionId }): ReactElement | null {
  const labelId = useId();
  const { bindings, problems } = useShortcutBindings();
  const recorder = useShortcutRecording(props.id);
  const action = actionById(props.id);

  if (!action) {
    return null;
  }

  const { platform } = currentShortcutEnv();
  const combo = bindings.get(props.id) ?? null;
  const problem = problems.find((each) => each.id === props.id);
  const { message, recording } = recorder;
  const hint = recording && !message ? "Esc cancels. Backspace clears." : (message?.text ?? "");

  return (
    <div className="shortcut-picker" data-testid={`shortcut-${props.id}`}>
      <span id={labelId} className="shortcut-label">
        {action.label}
      </span>
      <button
        type="button"
        className="shortcut-chip"
        aria-labelledby={labelId}
        aria-pressed={recording}
        onClick={recorder.start}
        onKeyDown={recorder.onKeyDown}
        onBlur={recorder.cancel}
      >
        {chipText(recording, combo, platform)}
      </button>
      {isChanged(combo, action, platform) && (
        <button type="button" className="shortcut-reset" onClick={recorder.reset}>
          Reset
        </button>
      )}
      <p className="shortcut-note" data-kind={message?.kind} role={message ? "alert" : undefined}>
        {hint}
      </p>
      {problem && (
        <p className="shortcut-note" data-kind="error" role="alert">
          {problem.reason}; using the default.
        </p>
      )}
    </div>
  );
}
