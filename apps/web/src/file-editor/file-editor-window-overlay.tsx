import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactElement,
  type RefObject,
} from "react";

import { highlightEditorWindow } from "./file-editor-window-spans.ts";
import { visibleEditorRows, type EditorRow } from "./file-editor-window.ts";
import "./file-editor-window.css";

export function FileEditorWindowOverlay(props: {
  value: string;
  language: string | null;
  wrap: boolean;
  input: RefObject<HTMLTextAreaElement | null>;
  onPainted(value: string): void;
}): ReactElement {
  const { value, language, wrap, input, onPainted } = props;
  const [settled, setSettled] = useState(value);
  const [rows, setRows] = useState<EditorRow[]>([]);
  const mirror = useRef<HTMLDivElement>(null);
  const highlighted = useMemo(() => highlightEditorWindow(settled, language), [settled, language]);

  useEffect(() => {
    const timer = window.setTimeout(() => setSettled(value), 150);

    return () => window.clearTimeout(timer);
  }, [value]);

  useLayoutEffect(() => {
    const element = input.current;
    const measure = mirror.current;
    const node = measure?.firstChild;

    if (!element || !measure || !(node instanceof Text)) {
      return;
    }

    let frame = 0;

    measure.style.whiteSpace = wrap ? "pre-wrap" : "pre";

    function paint(): void {
      frame = 0;
      measure!.style.width = `${element!.clientWidth}px`;
      measure!.style.transform = `translate(${-element!.scrollLeft}px, ${-element!.scrollTop}px)`;

      const box = element!.getBoundingClientRect();
      const range = document.createRange();
      const rect = (at: number): DOMRect => {
        range.setStart(node!, at);
        range.setEnd(node!, at + 1);

        return range.getBoundingClientRect();
      };
      const leading =
        settled.length === 0
          ? 0
          : rect(0).top -
            measure!.getBoundingClientRect().top -
            parseFloat(getComputedStyle(measure!).paddingTop);
      const visible = visibleEditorRows(settled, rect, {
        top: box.top,
        bottom: box.top + element!.clientHeight,
        left: box.left + parseFloat(getComputedStyle(element!).paddingLeft),
        right: box.left + element!.clientWidth,
      });

      setRows(
        visible.map((row) => ({
          ...row,
          top: row.top - box.top - leading,
          left: row.left - box.left,
        })),
      );
      onPainted(settled);
    }

    function schedule(): void {
      if (frame === 0) {
        frame = requestAnimationFrame(paint);
      }
    }

    const resize = new ResizeObserver(schedule);

    resize.observe(element);
    element.addEventListener("scroll", schedule);
    schedule();

    return () => {
      resize.disconnect();
      element.removeEventListener("scroll", schedule);
      cancelAnimationFrame(frame);
    };
  }, [settled, wrap, input, onPainted]);

  return (
    <div className="fe-overlay" aria-hidden="true">
      <div className="fe-overlay-inner fe-window-mirror" ref={mirror}>
        {settled}
      </div>
      {value === settled &&
        rows.map((row, index) => (
          <div key={row.start} className="fe-window-row" style={{ top: row.top, left: row.left }}>
            {highlighted(row.start, row.end).map((span, at) => (
              <span key={at} className={span.tone ?? undefined}>
                {span.text}
              </span>
            ))}
            {(index === 0 || rows[index - 1]?.line !== row.line) && (
              <span className="fe-window-number" style={{ left: -row.left }}>
                {row.line}
              </span>
            )}
          </div>
        ))}
    </div>
  );
}
