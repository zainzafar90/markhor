import { useEffect, useRef, type KeyboardEvent, type ReactElement } from "react";

import { FileEditorOverlay, RICH_LIMIT_CHARS } from "./file-editor-overlay.tsx";

export type SurfaceProps = {
  path: string;
  value: string;
  language: string | null;
  wrap: boolean;
  initialScroll: number;
  onChange(text: string): void;
  onExit(): void;
};

export function FileEditorSurface(props: SurfaceProps): ReactElement {
  const input = useRef<HTMLTextAreaElement>(null);
  const inner = useRef<HTMLDivElement>(null);
  const rich = props.value.length <= RICH_LIMIT_CHARS;
  const { initialScroll } = props;

  useEffect(() => {
    const element = input.current;

    if (element) {
      element.scrollTop = initialScroll;
      element.focus({ preventScroll: true });
    }
  }, [initialScroll]);

  function follow(): void {
    const element = input.current;

    if (element && inner.current) {
      inner.current.style.transform = `translate(${-element.scrollLeft}px, ${-element.scrollTop}px)`;
    }
  }

  useEffect(follow, [rich, props.wrap]);

  function keys(event: KeyboardEvent): void {
    if (event.key === "Escape" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      event.stopPropagation();
      props.onExit();
    }
  }

  return (
    <div className="fe-surface md-code" data-wrap={props.wrap} data-rich={rich}>
      {rich && (
        <FileEditorOverlay
          value={props.value}
          language={props.language}
          onInner={(element) => {
            inner.current = element;
          }}
        />
      )}
      <textarea
        ref={input}
        className="fe-input"
        aria-label={`Edit ${props.path}`}
        value={props.value}
        wrap={props.wrap ? "soft" : "off"}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        autoComplete="off"
        onChange={(event) => props.onChange(event.target.value)}
        onScroll={follow}
        onKeyDown={keys}
      />
    </div>
  );
}
