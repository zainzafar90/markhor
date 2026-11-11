import { useId, type ReactElement } from "react";

import { PlusIcon } from "../art/panel-icons.tsx";
import {
  actionById,
  defaultCombo,
  defaultSecond,
  pairable,
  secondSlot,
  slotAction,
  type ActionId,
} from "./shortcut-actions.ts";
import { sameCombo, type Combo, type Platform } from "./shortcut-combo.ts";
import { comboKeys } from "./shortcut-label.ts";
import { BROWSER_NOTE } from "./shortcut-reserved.ts";
import { isAppOnly } from "./shortcut-rows.ts";
import { currentShortcutEnv, useShortcutBindings } from "./use-shortcut-bindings.ts";
import { useShortcutRecording, type Recording } from "./use-shortcut-recording.ts";
import "../styles/shortcut-picker.css";

function ChipFace(props: {
  recording: boolean;
  combo: Combo | null;
  empty: string;
  platform: Platform;
}): ReactElement {
  if (props.recording) {
    return <>Press keys…</>;
  }

  if (props.combo === null) {
    return <span className="shortcut-empty">{props.empty}</span>;
  }

  return (
    <>
      {comboKeys(props.combo, props.platform).map((key) => (
        <kbd key={key} className="kbd">
          {key}
        </kbd>
      ))}
    </>
  );
}

function isChanged(combo: Combo | null, fallback: Combo | null): boolean {
  if (combo === null || fallback === null) {
    return combo !== fallback;
  }

  return !sameCombo(combo, fallback);
}

type ChipProps = {
  recorder: Recording;
  combo: Combo | null;
  empty: string;
  platform: Platform;
  label: { id?: string; text?: string };
};

function SlotChip(props: ChipProps): ReactElement {
  const { recorder, label } = props;
  const adding = props.combo === null && !recorder.recording && props.empty === "Add key";

  return (
    <button
      type="button"
      className={adding ? "shortcut-add" : "shortcut-chip"}
      aria-labelledby={label.id}
      aria-label={label.text}
      aria-pressed={recorder.recording}
      onClick={recorder.start}
      onKeyDown={recorder.onKeyDown}
      onBlur={recorder.cancel}
    >
      {adding && <PlusIcon size={12} />}
      {adding ? (
        props.empty
      ) : (
        <ChipFace
          recording={recorder.recording}
          combo={props.combo}
          empty={props.empty}
          platform={props.platform}
        />
      )}
    </button>
  );
}

function SlotNote(props: { recorder: Recording }): ReactElement {
  const { message, conflict } = props.recorder;
  const hint = message?.text ?? "";

  return (
    <p className="shortcut-note" data-kind={message?.kind} role={message ? "alert" : undefined}>
      {hint}
      {conflict && (
        <button type="button" className="shortcut-swap" onClick={props.recorder.swap}>
          Swap with {props.recorder.conflictLabel}
        </button>
      )}
    </p>
  );
}

export function ShortcutPicker(props: { id: ActionId }): ReactElement | null {
  const labelId = useId();
  const { bindings, problems } = useShortcutBindings();
  const first = useShortcutRecording(props.id);
  const second = useShortcutRecording(secondSlot(props.id));
  const action = actionById(props.id);

  if (!action) {
    return null;
  }

  const env = currentShortcutEnv();
  const combo = bindings.get(props.id) ?? null;
  const other = bindings.get(secondSlot(props.id)) ?? null;
  const changed =
    isChanged(combo, defaultCombo(action, env.platform)) ||
    isChanged(other, defaultSecond(action, env.platform));
  const slotProblems = problems.filter((each) => slotAction(each.id)?.id === props.id);

  return (
    <div className="shortcut-picker" data-testid={`shortcut-${props.id}`}>
      <span id={labelId} className="shortcut-label">
        {action.label}
        {action.hold && <span className="shortcut-tag">Hold</span>}
        {(isAppOnly(combo, env) || isAppOnly(other, env)) && (
          <span className="visually-hidden">, {BROWSER_NOTE}</span>
        )}
      </span>
      <SlotChip
        recorder={first}
        combo={combo}
        empty="Unassigned"
        platform={env.platform}
        label={{ id: labelId }}
      />
      {pairable(props.id) && (
        <SlotChip
          recorder={second}
          combo={other}
          empty="Add key"
          platform={env.platform}
          label={{ text: `${action.label}, second key` }}
        />
      )}
      {!pairable(props.id) && <span className="shortcut-add-slot" aria-hidden="true" />}
      {changed && (
        <button type="button" className="shortcut-reset" onClick={first.reset}>
          Reset
        </button>
      )}
      <SlotNote recorder={first} />
      <SlotNote recorder={second} />
      {slotProblems.map((problem) => (
        <p key={problem.id} className="shortcut-note" data-kind="error" role="alert">
          {problem.reason}
          {problem.id === props.id && combo !== null && "; using the default."}
        </p>
      ))}
    </div>
  );
}
