import { useEffect, useRef, useState, type KeyboardEvent, type ReactElement } from "react";

import { FileEditorOverlay, RICH_LIMIT_CHARS } from "./file-editor-overlay.tsx";
import { indentEdit } from "./file-editor-indent.ts";
import { FileEditorWindowOverlay } from "./file-editor-window-overlay.tsx";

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
  const [painted, setPainted] = useState<string | null>(null);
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

  function keys(event: KeyboardEvent<HTMLTextAreaElement>): void {
    if (
      event.key === "Tab" &&
      !event.shiftKey &&
      !event.nativeEvent.isComposing &&
      !event.ctrlKey &&
      !event.metaKey &&
      !event.altKey
    ) {
      const element = event.currentTarget;
      const start = element.selectionStart;
      const end = element.selectionEnd;
      const edit = indentEdit(element.value, start, end);

      element.setSelectionRange(edit.start, edit.end);

      if (document.execCommand("insertText", false, edit.insert)) {
        event.preventDefault();
        event.stopPropagation();
        props.onChange(element.value);

        if (start !== end) {
          element.setSelectionRange(edit.start, edit.start + edit.insert.length);
        }
      } else {
        element.setSelectionRange(start, end);
      }

      return;
    }

    if (event.key === "Escape" && !event.nativeEvent.isComposing) {
      event.preventDefault();
      event.stopPropagation();
      props.onExit();
    }
  }

  return (
    <div className="fe-surface md-code" data-wrap={props.wrap} data-rich="true">
      {rich && (
        <FileEditorOverlay
          value={props.value}
          language={props.language}
          onInner={(element) => {
            inner.current = element;
          }}
        />
      )}
      {!rich && (
        <FileEditorWindowOverlay
          value={props.value}
          language={props.language}
          wrap={props.wrap}
          input={input}
          onPainted={setPainted}
        />
      )}
      <textarea
        ref={input}
        className="fe-input"
        data-large={!rich}
        data-painted={painted === props.value}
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
