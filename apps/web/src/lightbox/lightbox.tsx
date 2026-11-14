import { useState, type KeyboardEvent, type ReactElement } from "react";

import { CloseIcon } from "../art/icon.tsx";
import { stageBox, stepIndex, type Size } from "./lightbox-fit.ts";
import { LightboxFull } from "./items/lightbox-full.tsx";
import type { LightboxItem } from "./items/lightbox-item.ts";
import { LightboxNav } from "./lightbox-nav.tsx";
import { LightboxStage } from "./lightbox-stage.tsx";
import { useLightboxFrame } from "./use-lightbox-frame.ts";
import { useLightboxSwipe } from "./use-lightbox-swipe.ts";
import "./lightbox.css";

type Measured = { key: string; size: Size };

/* the one image viewer; items in transcript order */
export function Lightbox(props: {
  items: readonly LightboxItem[];
  start: number;
  onClose(): void;
}): ReactElement | null {
  const { items } = props;
  const { dialog, viewport } = useLightboxFrame();
  const [index, setIndex] = useState(props.start);
  const [actual, setActual] = useState(false);
  const [measured, setMeasured] = useState<Measured | null>(null);
  const item = items[index];
  const many = items.length > 1;
  const box = stageBox(viewport, many);

  function step(by: 1 | -1): void {
    const next = stepIndex(index, items.length, by);

    if (next !== index) {
      setIndex(next);
      setActual(false);
    }
  }

  const swipe = useLightboxSwipe(step);

  function onKeyDown(event: KeyboardEvent): void {
    const onDialog = event.target === event.currentTarget;

    if (many && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
      event.preventDefault();
      step(event.key === "ArrowRight" ? 1 : -1);
    } else if (onDialog && (event.key === " " || event.key === "Enter")) {
      event.preventDefault();
      setActual((current) => !current);
    }
  }

  if (item === undefined) {
    return null;
  }

  const position = many ? `, image ${index + 1} of ${items.length}` : "";
  const natural = measured?.key === item.key ? measured.size : null;

  return (
    <dialog
      ref={dialog}
      className="lightbox"
      data-gallery={many}
      tabIndex={-1}
      aria-modal="true"
      aria-label={`${item.name}${position}`}
      onKeyDown={onKeyDown}
      onCancel={(event) => {
        event.preventDefault();
        props.onClose();
      }}
      onClick={(event) => {
        if (
          event.target === event.currentTarget ||
          event.target === event.currentTarget.firstElementChild
        ) {
          props.onClose();
        }
      }}
    >
      <div className="lightbox-scroll" data-actual={actual} {...swipe}>
        <figure className="lightbox-figure" key={item.key}>
          <LightboxFull
            item={item}
            render={(full) => (
              <LightboxStage
                item={item}
                full={full}
                box={box}
                natural={natural}
                actual={actual}
                onMeasure={(size) => setMeasured({ key: item.key, size })}
                onToggle={() => setActual((current) => !current)}
              />
            )}
          />
          <figcaption className="lightbox-caption">{item.name}</figcaption>
        </figure>
      </div>
      <button type="button" className="lightbox-close" aria-label="Close" onClick={props.onClose}>
        <CloseIcon size={16} />
      </button>
      {many && <LightboxNav index={index} count={items.length} onStep={step} />}
      <p className="visually-hidden" aria-live="polite">
        {`${item.name}${position}`}
      </p>
    </dialog>
  );
}
