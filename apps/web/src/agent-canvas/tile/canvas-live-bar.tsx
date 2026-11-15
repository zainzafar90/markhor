import { useRef, type ReactElement } from "react";

/* label stays: an agent wrote this page */
export function CanvasLiveBar(props: {
  title: string;
  onStop(): void;
  onFull(opener: HTMLElement | null): void;
}): ReactElement {
  const full = useRef<HTMLButtonElement>(null);

  return (
    <div className="canvas-live-bar">
      <span className="canvas-caption">{props.title}</span>
      <button type="button" className="canvas-bar-button" onClick={props.onStop}>
        Stop
      </button>
      <button
        ref={full}
        type="button"
        className="canvas-bar-button"
        onClick={() => props.onFull(full.current)}
      >
        Full size
      </button>
    </div>
  );
}
