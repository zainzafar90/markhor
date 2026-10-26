import { useEffect, useMemo, useRef, useState, type PointerEvent, type ReactElement } from "react";

import { ModalDialog } from "../shell/modal-dialog.tsx";
import { svgDataUrl } from "./rich-diagram-guard.ts";
import { fitView, pinchRatio, zoomAt, type Point, type View } from "./rich-zoom-math.ts";

const NATURAL = { w: 1000, h: 600 };

function gap(a: Point, b: Point): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

function local(event: PointerEvent): Point {
  const rect = event.currentTarget.getBoundingClientRect();

  return { x: event.clientX - rect.left, y: event.clientY - rect.top };
}

function ZoomSurface(props: { url: string; width: number | null }): ReactElement {
  const box = useRef<HTMLDivElement>(null);
  const pointers = useRef(new Map<number, Point>());
  const pinchGap = useRef(0);
  const [view, setView] = useState<View>({ scale: 1, x: 0, y: 0 });
  const [size, setSize] = useState(NATURAL);

  function fit(next: { w: number; h: number }): void {
    const rect = box.current?.getBoundingClientRect();

    if (rect) {
      setView(fitView(next, { w: rect.width, h: rect.height }));
    }
  }

  function zoomBy(factor: number): void {
    const rect = box.current?.getBoundingClientRect();

    if (rect) {
      setView((v) => zoomAt(v, factor, { x: rect.width / 2, y: rect.height / 2 }));
    }
  }

  function onPointerMove(event: PointerEvent<HTMLDivElement>): void {
    const last = pointers.current.get(event.pointerId);

    if (last === undefined) {
      return;
    }

    const at = local(event);
    const others = [...pointers.current.entries()].filter(([id]) => id !== event.pointerId);

    pointers.current.set(event.pointerId, at);

    if (others.length === 1 && others[0]) {
      const next = gap(at, others[0][1]);

      setView((v) => zoomAt(v, pinchRatio(pinchGap.current, next), at));
      pinchGap.current = next;
    } else {
      setView((v) => ({ ...v, x: v.x + at.x - last.x, y: v.y + at.y - last.y }));
    }
  }

  function onPointerDown(event: PointerEvent<HTMLDivElement>): void {
    event.currentTarget.setPointerCapture(event.pointerId);
    pointers.current.set(event.pointerId, local(event));

    const [first, second] = [...pointers.current.values()];

    pinchGap.current = first && second ? gap(first, second) : 0;
  }

  useEffect(() => {
    const element = box.current;

    if (element === null) {
      return;
    }

    /* non-passive: the wheel zooms the picture, not the page */
    const onWheel = (event: WheelEvent): void => {
      const rect = element.getBoundingClientRect();
      const at = { x: event.clientX - rect.left, y: event.clientY - rect.top };

      event.preventDefault();
      setView((v) => zoomAt(v, Math.exp(-event.deltaY * 0.002), at));
    };

    element.addEventListener("wheel", onWheel, { passive: false });

    return () => element.removeEventListener("wheel", onWheel);
  }, []);

  return (
    <>
      <div
        ref={box}
        className="rich-zoom"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={(event) => pointers.current.delete(event.pointerId)}
        onPointerCancel={(event) => pointers.current.delete(event.pointerId)}
      >
        <img
          className="rich-zoom-img"
          src={props.url}
          alt="Diagram, enlarged"
          draggable={false}
          width={size.w}
          height={size.h}
          style={{ transform: `translate(${view.x}px, ${view.y}px) scale(${view.scale})` }}
          onLoad={(event) => {
            const next = {
              w: props.width ?? event.currentTarget.naturalWidth,
              h:
                (event.currentTarget.naturalHeight / event.currentTarget.naturalWidth) *
                (props.width ?? event.currentTarget.naturalWidth),
            };

            setSize(next);
            fit(next);
          }}
        />
      </div>
      <div className="rich-zoom-bar">
        <button type="button" className="md-code-action" onClick={() => zoomBy(1.4)}>
          Zoom in
        </button>
        <button type="button" className="md-code-action" onClick={() => zoomBy(1 / 1.4)}>
          Zoom out
        </button>
        <button type="button" className="md-code-action" onClick={() => fit(size)}>
          Fit
        </button>
      </div>
    </>
  );
}

/* its own picture URL, nothing to free on close */
export function DiagramZoomDialog(props: {
  svg: string;
  width: number | null;
  onClose(): void;
}): ReactElement {
  const url = useMemo(() => svgDataUrl(props.svg), [props.svg]);

  return (
    <ModalDialog title="Diagram" onClose={props.onClose} wide>
      <ZoomSurface url={url} width={props.width} />
    </ModalDialog>
  );
}
