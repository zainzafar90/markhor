import { useSyncExternalStore, type PointerEvent, type ReactElement } from "react";

import { MicIcon } from "../art/icon.tsx";
import type { ComposerText } from "../composer/use-composer-text.ts";
import { IS_MAC } from "../shortcuts/shortcut-platform.ts";
import type { Combo } from "../shortcuts/shortcut-combo.ts";
import { comboLabel } from "../shortcuts/shortcut-label.ts";
import { shellDictation } from "./dictation-shell.ts";
import { mirrorParts } from "./dictation-mirror.ts";
import { DictationMirror } from "./dictation-mirror.tsx";
import {
  dismissRecovered,
  recoveredFor,
  subscribeRecovered,
} from "./recovery/dictation-recovery.ts";
import { DictationStrip } from "./dictation-strip.tsx";
import type { TakeController, TakeView } from "./dictation-take-types.ts";
import { useDictation } from "./use-dictation.ts";
import "../styles/dictation.css";

function openSystemSettings(): void {
  shellDictation()
    ?.openSettings()
    .catch((error: unknown) => console.warn("markhor: cannot open System Settings", error));
}

function title(open: boolean, combo: Combo | null): string {
  if (open) {
    return "Stop dictation";
  }

  const keys = combo ? ` (${comboLabel(combo, IS_MAC ? "mac" : "other")})` : "";

  return `Hold to talk, or click to start${keys}`;
}

function MicButton(props: {
  controller: TakeController;
  view: TakeView;
  combo: Combo | null;
}): ReactElement {
  const { controller, view } = props;
  const open = view.phase === "listening" || view.phase === "starting";

  /* capture keeps release if pointer slides off */
  function down(event: PointerEvent<HTMLButtonElement>): void {
    if (event.button === 0) {
      event.currentTarget.setPointerCapture(event.pointerId);
      controller.press("pointer");
    }
  }

  return (
    <button
      type="button"
      className={
        open ? "control-trigger dictation-mic dictation-mic-on" : "control-trigger dictation-mic"
      }
      data-testid="dictation-mic"
      aria-label={open ? "Stop dictation" : "Dictate"}
      aria-pressed={open}
      aria-busy={view.phase === "finishing" || undefined}
      title={title(open, props.combo)}
      onPointerDown={down}
      onPointerUp={() => controller.release("pointer")}
      onPointerCancel={() => controller.cancelHold("pointer")}
      /* detail 0 means keyboard activation */
      onClick={(event) => event.detail === 0 && controller.toggle()}
    >
      <MicIcon size={14} />
    </button>
  );
}

/* composer mic slot: button and strip */
export function DictationMic(props: {
  draft: ComposerText;
  conversationId: string;
}): ReactElement | null {
  const { recognizer, state, anchor, controller, combo, showMic, voiceHasMic } = useDictation(
    props.draft,
    props.conversationId,
  );

  const recovered = useSyncExternalStore(
    (listener) => subscribeRecovered(props.conversationId, listener),
    () => recoveredFor(props.conversationId),
  );
  const notice = state.notice ?? recovered[0] ?? null;

  if (recognizer === null && state.view.phase === "idle" && notice === null) {
    return null;
  }

  const { view } = state;
  const partial = view.phase === "listening" ? view.shown.partial : "";

  return (
    <>
      <DictationMirror
        input={props.draft.input}
        parts={mirrorParts(anchor(), props.draft.text, partial)}
      />
      {recognizer !== null && showMic && !voiceHasMic && (
        <MicButton controller={controller} view={state.view} combo={combo} />
      )}
      <DictationStrip
        state={{ ...state, notice }}
        levels={recognizer?.levels ?? false}
        onOpenSettings={openSystemSettings}
        onDismiss={() => {
          if (state.notice === null) {
            dismissRecovered(props.conversationId);
          } else {
            controller.dismiss();
          }
        }}
      />
    </>
  );
}
