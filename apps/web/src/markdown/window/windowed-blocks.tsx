import { useEffect, useRef, useState, type ReactElement } from "react";

import { MarkdownBlocks } from "../blocks/markdown-block-view.tsx";
import type { MdBlock } from "../parse/markdown-tree.ts";
import { firstRevealed, hasHidden, nextRevealed } from "./markdown-window.ts";

const AHEAD_PX = 1200;

export function WindowedBlocks(props: {
  blocks: readonly MdBlock[];
  streaming: boolean;
}): ReactElement {
  const { blocks, streaming } = props;
  const [revealed, setRevealed] = useState(() =>
    firstRevealed(streaming || typeof IntersectionObserver !== "function"),
  );
  const sentinel = useRef<HTMLDivElement>(null);
  const hidden = hasHidden(revealed, blocks.length);

  /* re-observe to re-check after each step */
  useEffect(() => {
    const element = sentinel.current;

    if (
      !hasHidden(revealed, blocks.length) ||
      element === null ||
      typeof IntersectionObserver !== "function"
    ) {
      return undefined;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.at(-1)?.isIntersecting) {
          setRevealed((now) => nextRevealed(now, blocks.length));
        }
      },
      { rootMargin: `${AHEAD_PX}px 0px` },
    );

    observer.observe(element);

    return () => observer.disconnect();
  }, [revealed, blocks.length]);

  return (
    <>
      <MarkdownBlocks blocks={hidden ? blocks.slice(0, revealed) : blocks} />
      {hidden && (
        <div
          ref={sentinel}
          className="md-window-more"
          aria-hidden="true"
          onClick={() => setRevealed(blocks.length)}
        />
      )}
    </>
  );
}
