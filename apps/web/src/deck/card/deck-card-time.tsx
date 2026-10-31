import { useEffect, useRef, useState, type ReactElement } from "react";

import { relativeTime } from "../../conversations/relative-time.ts";
import type { ChatRow } from "../../conversations/sidebar-chat-rows.ts";
import { chatStatus } from "../../status/chat-status.ts";
import { formatRunClock } from "../state/deck-run-clock.ts";
import { useDeckRunStart } from "../state/use-deck-run-start.ts";

/* ticks by writing the text node; no render per second */
function RunClock(props: { since: number }): ReactElement {
  const node = useRef<HTMLTimeElement>(null);
  const [first] = useState(() => formatRunClock(Date.now() - props.since));

  useEffect(() => {
    const write = (): void => {
      if (node.current) {
        node.current.textContent = formatRunClock(Date.now() - props.since);
      }
    };
    const timer = window.setInterval(write, 1_000);

    write();

    return () => window.clearInterval(timer);
  }, [props.since]);

  return (
    <time className="deck-time deck-time-run tabular" ref={node}>
      {first}
    </time>
  );
}

/* running: elapsed run time; otherwise how long ago */
export function DeckCardTime(props: { row: ChatRow; now: number }): ReactElement | null {
  const { row } = props;
  const working = chatStatus(row) === "working";
  const since = useDeckRunStart(row, working);

  if (since !== null) {
    return <RunClock since={since} />;
  }

  const time = row.lastActivityAt === null ? null : relativeTime(row.lastActivityAt, props.now);

  return time === null ? null : <time className="deck-time tabular">{time}</time>;
}
