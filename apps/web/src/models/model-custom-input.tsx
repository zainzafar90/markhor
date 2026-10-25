import {
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  type ToggleEvent,
} from "react";

import { placeElement } from "../ui/placement.ts";
import { modelIdProblem } from "./model-choices.ts";

/* a popover: the composer row keeps its size */
export function ModelCustomInput(props: {
  initial: string;
  anchor: RefObject<HTMLElement | null>;
  onSave(model: string): void;
  onCancel(): void;
  /* an outside click: focus stays where it landed */
  onDismiss(): void;
}): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const inputId = useId();
  const problemId = useId();
  const [text, setText] = useState(props.initial);
  const [problem, setProblem] = useState<string | null>(null);

  /* every render: a problem line resizes it */
  useLayoutEffect(() => {
    const element = box.current;
    const anchor = props.anchor.current;

    if (!element || !anchor) {
      return;
    }

    if (!element.matches(":popover-open")) {
      element.showPopover();
      input.current?.focus({ preventScroll: true });
    }

    placeElement(element, anchor, { align: "end" });
  });

  function save(): void {
    const id = text.trim();
    const found = modelIdProblem(id);

    if (found !== null) {
      setProblem(found);
      return;
    }

    props.onSave(id);
  }

  /* inside the composer form: Enter must not send */
  function onKeyDown(event: KeyboardEvent<HTMLInputElement>): void {
    if (event.key === "Enter" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      save();
    }

    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      props.onCancel();
    }
  }

  return (
    <div
      ref={box}
      className="model-custom"
      popover="auto"
      onToggle={(event: ToggleEvent<HTMLDivElement>) => {
        if (event.newState === "closed") {
          props.onDismiss();
        }
      }}
    >
      <div className="model-custom-row">
        <label htmlFor={inputId} className="visually-hidden">
          Custom model id
        </label>
        <input
          ref={input}
          id={inputId}
          className="model-custom-input"
          placeholder="model id"
          spellCheck={false}
          autoCapitalize="off"
          autoComplete="off"
          value={text}
          aria-invalid={problem !== null || undefined}
          aria-describedby={problem === null ? undefined : problemId}
          onChange={(event) => {
            setText(event.target.value);
            setProblem(null);
          }}
          onKeyDown={onKeyDown}
        />
        <button type="button" className="model-custom-action" onClick={save}>
          Use
        </button>
        <button type="button" className="model-custom-action" onClick={props.onCancel}>
          Cancel
        </button>
      </div>
      {problem !== null && (
        <p id={problemId} role="alert" className="model-custom-problem">
          {problem}
        </p>
      )}
    </div>
  );
}
