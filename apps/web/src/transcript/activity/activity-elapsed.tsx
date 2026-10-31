import { useEffect, useRef, useState, type ReactElement } from "react";

import { formatElapsed } from "../run/transcript-run-clock.ts";

/* ticks by writing the text node; no render per second */
export function ActivityElapsed(props: { since: number }): ReactElement {
  const node = useRef<HTMLSpanElement>(null);
  const [first] = useState(() => formatElapsed(Date.now() - props.since));

  useEffect(() => {
    const write = (): void => {
      if (node.current) {
        node.current.textContent = formatElapsed(Date.now() - props.since);
      }
    };
    const timer = window.setInterval(write, 1_000);

    write();

    return () => window.clearInterval(timer);
  }, [props.since]);

  return (
    <span className="run-elapsed" ref={node} aria-hidden="true">
      {first}
    </span>
  );
}
