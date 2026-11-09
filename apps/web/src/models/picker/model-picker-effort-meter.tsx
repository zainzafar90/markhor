import {
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type PointerEvent,
  type ReactElement,
} from "react";

import { isRovingKey, rovingIndex } from "../../ui/roving-keys.ts";
import { heatFor } from "./model-picker-effort-heat.ts";
import { stopAt } from "./model-picker-effort.ts";
import { effortName } from "./model-picker-effort-names.ts";
import { useEffortHeat } from "./use-effort-heat.ts";
import "../../styles/model-picker-effort.css";

/* a drag previews; the level saves on release */
export type PickerEffort = {
  options: readonly string[];
  value: string;
  onChange(value: string): void;
};

export function ModelPickerEffort(props: PickerEffort): ReactElement {
  const { options } = props;
  const buttons = useRef<(HTMLButtonElement | null)[]>([]);
  const [drag, setDrag] = useState<number | null>(null);
  const saved = Math.max(0, options.indexOf(props.value));
  const current = drag ?? saved;
  const shown = options[current] ?? props.value;
  const heat = heatFor(shown, options);
  const canvas = useRef<HTMLCanvasElement>(null);

  const dragging = drag !== null;

  useEffortHeat(canvas, heat);

  useEffect(() => {
    if (!dragging) {
      return;
    }

    /* escape cancels the drag, not the picker */
    const onEscape = (event: globalThis.KeyboardEvent): void => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        setDrag(null);
      }
    };

    window.addEventListener("keydown", onEscape, true);

    return () => window.removeEventListener("keydown", onEscape, true);
  }, [dragging]);

  function pick(index: number): void {
    const option = options[index];

    if (option !== undefined && index !== saved) {
      props.onChange(option);
    }
  }

  function stopOf(event: PointerEvent<HTMLDivElement>): number {
    const box = event.currentTarget.getBoundingClientRect();

    return stopAt(event.clientX - box.left, box.width, options.length);
  }

  function onPointerDown(event: PointerEvent<HTMLDivElement>): void {
    event.currentTarget.setPointerCapture(event.pointerId);
    setDrag(stopOf(event));
  }

  function onPointerUp(event: PointerEvent<HTMLDivElement>): void {
    if (drag !== null) {
      pick(stopOf(event));
      setDrag(null);
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    if (!isRovingKey(event.key)) {
      return;
    }

    event.preventDefault();
    const next = rovingIndex(
      event.key,
      saved,
      options.map(() => false),
    );

    pick(next);
    buttons.current[next]?.focus();
  }

  const style = { "--last-stop": options.length - 1, "--at": current } as CSSProperties;

  return (
    <div className="model-pop-effort">
      <div className="model-pop-effort-head">
        <span className="model-pop-effort-label">Effort</span>
        <span className="model-pop-effort-name">{effortName(shown)}</span>
      </div>
      <div
        className="model-pop-slider"
        role="radiogroup"
        aria-label="Effort"
        data-dragging={drag !== null || undefined}
        data-max={heat === 1 || undefined}
        style={style}
        onKeyDown={onKeyDown}
        onPointerDown={onPointerDown}
        onPointerMove={(event) => {
          if (drag !== null) {
            setDrag(stopOf(event));
          }
        }}
        onPointerUp={onPointerUp}
        onPointerCancel={() => setDrag(null)}
      >
        <span className="model-pop-slider-fill" />
        <canvas ref={canvas} className="model-pop-slider-heat" aria-hidden="true" />
        {options.map((option, index) => (
          <button
            key={option}
            ref={(node) => {
              buttons.current[index] = node;
            }}
            type="button"
            role="radio"
            className="model-pop-stop"
            aria-checked={index === saved}
            aria-label={effortName(option)}
            tabIndex={index === saved ? 0 : -1}
            data-lit={index <= current || undefined}
            /* detail 0: Space or assistive tech */
            onClick={(event) => {
              if (event.detail === 0) {
                pick(index);
              }
            }}
            style={{ "--stop-at": index } as CSSProperties}
          />
        ))}
        <span className="model-pop-slider-thumb" />
      </div>
    </div>
  );
}
