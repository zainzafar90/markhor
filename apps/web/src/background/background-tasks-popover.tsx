import {
  useLayoutEffect,
  useRef,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
} from "react";

import { useFollowAnchor } from "../ui/menu-follow-anchor.ts";
import { placeElement } from "../ui/placement.ts";
import { useMenuExit } from "../ui/use-menu-exit.ts";
import { BackgroundTasksList, type WakeupTime } from "./background-tasks-list.tsx";
import type { BackgroundTasks } from "./background-tasks-state.ts";
import "./background-tasks.css";

export function BackgroundTasksPopover(props: {
  anchor: RefObject<HTMLElement | null>;
  background: BackgroundTasks;
  wakeup: WakeupTime | null;
  onClose(refocus: boolean): void;
}): ReactElement {
  const { anchor } = props;
  const root = useRef<HTMLDivElement>(null);
  const { close, closing } = useMenuExit(root, props.onClose);

  useFollowAnchor(root, anchor, "start", close, "below");

  useLayoutEffect(() => {
    const element = root.current;
    const target = anchor.current;

    if (!element || !target) {
      return;
    }

    if (typeof element.showPopover === "function" && !element.matches(":popover-open")) {
      element.showPopover();
    }

    const place = (): void => {
      placeElement(element, target, { align: "start", prefer: "below" });
    };
    const resized = new ResizeObserver(place);

    place();
    resized.observe(element);

    return () => resized.disconnect();
  }, [anchor]);

  /* once per open: updates must not steal focus */
  useLayoutEffect(() => root.current?.focus({ preventScroll: true }), []);

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>): void {
    if (event.key === "Escape" && !closing.current) {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    }
  }

  return (
    <div
      ref={root}
      className="background-pop"
      role="dialog"
      aria-label="Background tasks"
      tabIndex={-1}
      popover="manual"
      onKeyDown={onKeyDown}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          close(false);
        }
      }}
    >
      <BackgroundTasksList background={props.background} wakeup={props.wakeup} />
    </div>
  );
}
