import { useQueries, useQuery } from "@tanstack/react-query";
import { Suspense, useEffect, useRef, useState, type ReactElement, type RefObject } from "react";

import { useAppSession } from "../app/app-context.tsx";
import { contextMeter } from "../context/context-meter-model.ts";
import { conversationsQuery } from "../conversations/use-conversations.ts";
import { useNow } from "../conversations/use-now.ts";
import { useEnvironments } from "../environments/environments-context.tsx";
import { HarnessMark } from "../harness/harness-mark.tsx";
import { useActionHotkey } from "../shortcuts/use-action-hotkey.ts";
import { IslandBar } from "./usage-island-bar.tsx";
import { islandView, resetShort } from "./usage-island-model.ts";
import { islandChatSession } from "./usage-island-session.ts";
import { chatUsageQuery, usageLimitsQuery } from "./usage-queries.ts";
import "./usage-island.css";
import { lazyPane } from "../ui/lazy-pane.tsx";

const IslandCard = lazyPane(
  () => import("./usage-island-card.tsx"),
  (module) => module.IslandCard,
);

/* closes on Escape or a press outside */
function useDismiss(open: boolean, close: () => void, root: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    if (!open) {
      return;
    }

    const onKey = (event: KeyboardEvent): void => {
      if (event.key !== "Escape") {
        return;
      }

      /* capture first, or the composer's esc stops the run */
      event.preventDefault();
      close();
    };
    const onPress = (event: PointerEvent): void => {
      if (event.target instanceof Node && root.current?.contains(event.target) !== true) {
        close();
      }
    };

    window.addEventListener("keydown", onKey, true);
    window.addEventListener("pointerdown", onPress);

    return () => {
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("pointerdown", onPress);
    };
  }, [open, close, root]);
}

/* desktop only: the deck mounts it */
export function UsageIsland(props: { chatId: string | null }): ReactElement | null {
  const session = useAppSession();
  const limits = useQuery(usageLimitsQuery(session));
  const now = useNow();
  const { sessions } = useEnvironments();
  const chats = useQueries({ queries: sessions.map(conversationsQuery) });
  const owner = islandChatSession(
    sessions,
    chats.map((query) => query.data),
    props.chatId,
  );
  const context = useQuery({
    ...chatUsageQuery(owner ?? session, props.chatId ?? ""),
    enabled: owner !== null,
  });
  const meter = contextMeter(owner === null ? null : (context.data?.context ?? null));
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const view = limits.data === undefined ? null : islandView(limits.data.agents, now);

  useActionHotkey("usage.island", view === null ? null : () => setOpen((was) => !was));
  useDismiss(open, () => setOpen(false), root);

  if (view === null) {
    return null;
  }

  const { primary } = view;

  return (
    <div ref={root} className="usage-island" data-open={open ? "true" : undefined}>
      <button
        type="button"
        className="island-pill"
        aria-expanded={open}
        aria-label={`Usage: ${primary.percent}% of the ${primary.label} limit`}
        onClick={() => setOpen(!open)}
      >
        <HarnessMark harness={primary.harness} />
        <span className="island-mono">{primary.percent}%</span>
        <IslandBar percent={primary.percent} level={primary.level} />
        <span className="island-mono island-faint">{resetShort(primary.reset)}</span>
      </button>
      {open && (
        <Suspense fallback={null}>
          <IslandCard view={view} meter={meter} now={now} />
        </Suspense>
      )}
    </div>
  );
}
