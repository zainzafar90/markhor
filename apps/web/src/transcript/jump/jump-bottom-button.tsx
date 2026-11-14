import { useSyncExternalStore, type ReactElement, type RefObject } from "react";

import { ArrowIcon } from "../../art/arrow-icons.tsx";
import { jumpGlyph, jumpLabel, showJumpToBottom } from "./jump-bottom.ts";
import "./jump-bottom.css";

export function JumpBottomButton(props: {
  viewport: RefObject<HTMLDivElement | null>;
  working: boolean;
  onJump(): void;
}): ReactElement | null {
  const { viewport, working } = props;

  const subscribe = (listener: () => void): (() => void) => {
    const element = viewport.current;

    element?.addEventListener("scroll", listener, { passive: true });
    return () => element?.removeEventListener("scroll", listener);
  };

  const shown = useSyncExternalStore(subscribe, () => {
    const element = viewport.current;

    return element !== null && showJumpToBottom(element);
  });

  if (!shown) {
    return null;
  }

  return (
    <button
      type="button"
      className="jump-bottom"
      aria-label={jumpLabel(working)}
      onClick={props.onJump}
    >
      <span className="jump-bottom-disc" aria-hidden="true">
        {jumpGlyph(working) === "dots" ? (
          <span className="jump-bottom-dots">
            <i />
            <i />
            <i />
          </span>
        ) : (
          <ArrowIcon to="down" size={14} />
        )}
      </span>
    </button>
  );
}
